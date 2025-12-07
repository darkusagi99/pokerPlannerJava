use std::path::Path;
use std::time::{Duration, Instant};
use actix::{Actor, ActorContext, StreamHandler, AsyncContext, Handler, Message, prelude::*, Addr};
use actix_web::{web, HttpRequest, HttpResponse, Error};
use actix_web_actors::ws;
use uuid::Uuid;

use crate::datastore::datastore::DataBase;
use tokio::sync::broadcast;
use crate::handlers::room_handlers::{add_or_update_vote, update_vote, NewVote};
use crate::objects::room::Room;
use crate::objects::ws::RoomWs;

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
        let db = self.db.clone();
        let room_id = self.room_id;
        let addr: Addr<Self> = ctx.address();
        actix::spawn(async move {
            eprintln!("[WS][room:{}] Preparing broadcast receiver", room_id);
            let mut map = db.room_broadcasts.lock().await;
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
                //let payload = serde_json::from_str(&text).unwrap();
                eprintln!("[WS][room:{}] <- text from client: {}", self.room_id, text);
                //let _ = update_vote(self.room_id, payload, self.db);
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
    use serde_json::json;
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
