use actix::{Actor, ActorContext, Addr, AsyncContext, Handler, Message, StreamHandler};
use actix_web::{web, Error, HttpRequest, HttpResponse};
use actix_web_actors::ws;
use serde_json::json;
use std::time::{Duration, Instant};
use uuid::Uuid;

use crate::datastore::datastore::DataBase;
use crate::find_in_store_mut;
use crate::handlers::room_handlers::{clear_votes, toggle_visibility, update_vote};
use crate::handlers::user_handlers::get_username;
use crate::objects::room::Room;
use crate::objects::vote::{Vote, WsMessage};
use crate::objects::ws::RoomWs;
use tokio::sync::broadcast;
use crate::handlers::card_handlers::get_card_label;

const HEARTBEAT_INTERVAL: Duration = Duration::from_secs(5);
const CLIENT_TIMEOUT: Duration = Duration::from_secs(10);

impl RoomWs {
    pub fn new(room_id: Uuid, db: DataBase) -> Self {
        Self { room_id, db, hb: Instant::now() }
    }

    fn start_heartbeat(&self, ctx: &mut ws::WebsocketContext<Self>) {
        ctx.run_interval(HEARTBEAT_INTERVAL, |act, ctx| {
            if Instant::now().duration_since(act.hb) > CLIENT_TIMEOUT {
                eprintln!("[WS][room:{}] Heartbeat timeout; stopping client session", act.room_id);
                ctx.stop();
                return;
            }
            eprintln!("[WS][room:{}] -> ping", act.room_id);
            ctx.ping(b"ping");
        });
    }

}

impl Actor for RoomWs {
    type Context = ws::WebsocketContext<Self>;

    fn started(&mut self, ctx: &mut Self::Context) {
        eprintln!("[WS][room:{}] Actor started; setting up heartbeat and broadcast subscription", self.room_id);
        self.start_heartbeat(ctx);

        // Acquire or create a broadcast sender for the room, then subscribe
        let db_broadcast = self.db.clone();
        let db_refresh = self.db.clone();
        let room_id = self.room_id;
        let addr: Addr<Self> = ctx.address();
        actix::spawn(async move {
            eprintln!("[WS][room:{}] Preparing broadcast receiver", room_id);
            let mut map = db_broadcast.room_broadcasts.lock().await;
            let sender = map.entry(room_id).or_insert_with(|| {
                let (tx, _rx) = broadcast::channel::<String>(32);
                tx
            }).clone();
            drop(map);
            let mut rx = sender.subscribe();
            loop {
                match rx.recv().await {
                    Ok(msg) => {
                        eprintln!("[WS][room:{}] <- broadcast message: {}", room_id, msg);
                        let _ = addr.try_send(ServerMsg(msg));
                    }
                    Err(broadcast::error::RecvError::Lagged(n)) => {
                        eprintln!("[WS][room:{}] Broadcast lagged by {} messages; continuing", room_id, n);
                        continue
                    },
                    Err(e) => {
                        eprintln!("[WS][room:{}] Broadcast channel closed: {}", room_id, e);
                        break
                    },
                }
            }
            eprintln!("[WS][room:{}] Broadcast receiver loop terminated", room_id);
        });

        // Publish an initial refresh when the WebSocket is opened so the new client gets the current room state
        actix::spawn(async move {
            let mut rooms = db_refresh.room_store.lock().await;
            if let Some(room) = find_in_store_mut!(rooms, id == room_id) {
                let _ = publish_room_refresh(&db_refresh, room_id, room).await;
            }
        });
    }
}

#[derive(Message)]
#[rtype(result = "()")]
struct ServerMsg(String);

impl Handler<ServerMsg> for RoomWs {
    type Result = ();
    fn handle(&mut self, msg: ServerMsg, ctx: &mut Self::Context) -> Self::Result {
        eprintln!("[WS][room:{}] -> send text to client: {}", self.room_id, msg.0);
        ctx.text(msg.0);
    }
}

impl StreamHandler<Result<ws::Message, ws::ProtocolError>> for RoomWs {
    fn handle(&mut self, msg: Result<ws::Message, ws::ProtocolError>, ctx: &mut Self::Context) {
        match msg {
            Ok(ws::Message::Ping(msg)) => {
                self.hb = Instant::now();
                eprintln!("[WS][room:{}] <- ping; -> pong", self.room_id);
                ctx.pong(&msg);
            }
            Ok(ws::Message::Pong(_)) => {
                self.hb = Instant::now();
                eprintln!("[WS][room:{}] <- pong", self.room_id);
            }
            Ok(ws::Message::Text(text)) => {
                eprintln!("[WS][room:{}] <- text from client: {}", self.room_id, text);
                // update_room_contents is async; it must be called by "spawn"
                // if not it's never called
                let room_id = self.room_id;
                let db = self.db.clone();
                let msg = text.to_string();
                actix::spawn(async move {
                    let _ = update_room_contents(msg, room_id, db).await;
                });
            }
            Ok(ws::Message::Close(reason)) => {
                if let Some(r) = reason { eprintln!("[WS][room:{}] <- close: code={:?} reason={}", self.room_id, r.code, r.description.unwrap_or_default()); }
                else { eprintln!("[WS][room:{}] <- close", self.room_id); }
                ctx.stop();
            }
            Err(e) => {
                eprintln!("[WS][room:{}] Protocol error: {}", self.room_id, e);
            }
            _ => {}
        }
    }
}

// Method to manage WebSocket content from client
pub async fn update_room_contents(ws_message: String, room_uuid: Uuid, database: DataBase) -> () {

    println!("[WS][room:{}] <- update_room_contents", room_uuid);
    // Parse the string of data into serde_json::Value.
    let message: WsMessage = serde_json::from_str(ws_message.as_str()).expect("Message should be valid json with fields voter_uuid, value, visibility, clear_all ");

    // Access parts of the data by indexing with square brackets.
    println!("Message check {}, {}, {}, {}", message.voter_uuid, message.value, message.visibility_toggle, message.clear_all);

    if !message.voter_uuid.is_empty() {
        // Message not empty, it's a vote to process
        let voter_uuid : Uuid = Uuid::parse_str(message.voter_uuid.as_str()).unwrap();
        let voter_name = get_username(voter_uuid, &database).await;
        let label = get_card_label(message.value, &database).await;

        let new_vote : Vote = Vote {
            voter_uuid,
            value : message.value,
            voter_name,
            label,
        };

        update_vote(room_uuid, new_vote, database).await;

    } else if message.visibility_toggle {
        // Case of visibility toggle
        toggle_visibility(room_uuid, database).await;

    } else if message.clear_all {
        // Case of clearing all messages and toggle visibility
        toggle_visibility(room_uuid, database.clone()).await;
        clear_votes(room_uuid, database).await;
    }

}

pub async fn ws_room(req: HttpRequest, stream: web::Payload, path: web::Path<Uuid>, db: web::Data<DataBase>) -> Result<HttpResponse, Error> {
    let room_id = *path;
    let remote = req.peer_addr();
    eprintln!("[WS][room:{}] Incoming WS upgrade from {:?}", room_id, remote);
    let ws = RoomWs::new(room_id, db.get_ref().clone());
    let res = ws::start(ws, &req, stream);
    if res.is_ok() { eprintln!("[WS][room:{}] WebSocket session started", room_id); } else { eprintln!("[WS][room:{}] WebSocket start failed: {:?}", room_id, res.as_ref().err()); }
    res
}

// Helper to publish a refresh message for a room
pub async fn publish_room_refresh(db: &DataBase, room_id: Uuid, room: &mut Room) {
    let votes = room.votes.clone();
    let visible = room.visible.clone();

    let msg = json!({"type":"refresh","room": room_id.to_string(),"votes":votes,"visible":visible}).to_string();
    let mut map = db.room_broadcasts.lock().await;
    let sender = map.entry(room_id).or_insert_with(|| {
        let (tx, _rx) = broadcast::channel::<String>(32);
        tx
    }).clone();
    match sender.send(msg.clone()) {
        Ok(cnt) => eprintln!("[WS][room:{}] Published refresh to {} subscribers: {}", room_id, cnt, msg),
        Err(e) => eprintln!("[WS][room:{}] Failed to publish refresh: {}", room_id, e),
    }
}
