use actix_web::{web, HttpRequest, HttpResponse};
use actix_ws::{handle, Message};
use futures_util::StreamExt;
use serde_json::json;
use uuid::Uuid;

use crate::datastore::datastore::DataBase;
use crate::find_in_store_mut;
use crate::handlers::card_handlers::get_card_label;
use crate::handlers::room_handlers::{clear_votes, toggle_visibility, update_vote};
use crate::handlers::user_handlers::get_username;
use crate::objects::room::Room;
use crate::objects::vote::{Vote, WsMessage};
use tokio::sync::broadcast;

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

pub async fn ws_room(
    req: HttpRequest,
    payload: web::Payload,
    path: web::Path<Uuid>,
    db: web::Data<DataBase>,
) -> actix_web::Result<HttpResponse> {
    let room_id = *path;
    let remote = req.peer_addr();
    eprintln!("[WS][room:{}] Incoming WS upgrade from {:?}", room_id, remote);

    let (response, mut session, mut msg_stream) = handle(&req, payload)?;
    eprintln!("[WS][room:{}] WebSocket session started", room_id);

    // Forward broadcast messages to this client
    let mut session_broadcast = session.clone();
    let db_broadcast = db.get_ref().clone();
    actix_web::rt::spawn(async move {
        eprintln!("[WS][room:{}] Preparing broadcast receiver", room_id);
        let mut map = db_broadcast.room_broadcasts.lock().await;
        let sender = map
            .entry(room_id)
            .or_insert_with(|| {
                let (tx, _rx) = broadcast::channel::<String>(32);
                tx
            })
            .clone();
        drop(map);
        let mut rx = sender.subscribe();
        while let Ok(msg) = rx.recv().await {
            eprintln!("[WS][room:{}] <- broadcast message: {}", room_id, msg);
            if session_broadcast.text(msg).await.is_err() {
                eprintln!("[WS][room:{}] session send failed; terminating broadcast loop", room_id);
                break;
            }
        }
        eprintln!("[WS][room:{}] Broadcast receiver loop terminated", room_id);
    });

    // Publish initial refresh for this client
    let db_refresh = db.get_ref().clone();
    actix_web::rt::spawn(async move {
        let mut rooms = db_refresh.room_store.lock().await;
        if let Some(room) = find_in_store_mut!(rooms, id == room_id) {
            let _ = publish_room_refresh(&db_refresh, room_id, room).await;
        }
    });

    // Process incoming client messages
    let db_incoming = db.get_ref().clone();
    actix_web::rt::spawn(async move {
        while let Some(Ok(msg)) = msg_stream.next().await {
            match msg {
                Message::Ping(bytes) => {
                    let _ = session.pong(&bytes).await;
                }
                Message::Pong(_) => {}
                Message::Text(text) => {
                    eprintln!("[WS][room:{}] <- text from client: {}", room_id, text);
                    let _ = update_room_contents(text.to_string(), room_id, db_incoming.clone()).await;
                }
                Message::Close(reason) => {
                    if let Some(r) = reason { eprintln!("[WS][room:{}] <- close: code={:?} reason={}", room_id, r.code, r.description.unwrap_or_default()); }
                    else { eprintln!("[WS][room:{}] <- close", room_id); }
                    break;
                }
                _ => {}
            }
        }
        let _ = session.close(None).await;
    });

    Ok(response)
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
