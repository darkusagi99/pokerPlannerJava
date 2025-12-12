use actix_web::{web, HttpResponse};

use crate::datastore::datastore::DataBase;
use crate::handlers::websocket_handler::publish_room_refresh;
use crate::objects::room::Room;
pub(crate) use crate::objects::vote::Vote;
use serde_json::json;
use uuid::Uuid;
use crate::{find_in_store, find_in_store_mut};

pub async fn get_rooms(db: web::Data<DataBase>) -> HttpResponse {
    HttpResponse::Ok().json(db.room_store.lock().await.clone())
}
pub async fn create_room(name: web::Json<String>, db: web::Data<DataBase>) -> HttpResponse {
    let name = name.into_inner();

    // Work with the user datastore under a single lock
    let mut store = db.room_store.lock().await;

    // Check if user already exists
    if store.iter().any(|u| u.name == name) {
        return HttpResponse::Conflict().json(json!({ "error": "Room with the same name already exists" }));
    }

    // Create and add user to datastore
    let new_room = Room {
        id: Uuid::new_v4(),
        name,
        visible: false,
        votes: vec![],
    };
    store.push(new_room.clone());

    HttpResponse::Created().json(new_room)
}

pub async fn get_room(room_id: web::Path<Uuid>, db: web::Data<DataBase>) -> HttpResponse {
    let id = *room_id;
    let store = db.room_store.lock().await;
    // Version Without macro
    //if let Some(room) = store.iter().find(|u| u.id == id).cloned() {
    // Same - With Macro
    if let Some(room) = find_in_store!(store, id == id, cloned) {
        HttpResponse::Ok().json(room)
    } else {
        HttpResponse::NotFound().json(json!({ "error": "Room not found" }))
    }
}

pub async fn delete_room(room_id: web::Path<Uuid>, db: web::Data<DataBase>) -> HttpResponse {
    let id = *room_id;

    // Acquire a mutable lock and remove the user if present
    let mut store = db.room_store.lock().await;
    if let Some(pos) = store.iter().position(|u| u.id == id) {
        store.remove(pos);
        HttpResponse::Ok().json(json!({ "deleted": id.to_string() }))
    } else {
        HttpResponse::NotFound().json(json!({ "error": "Room not found" }))
    }
}


// Update a vote from a room and a user
pub async fn update_vote(
    room_id: Uuid,
    new_vote: Vote,
    db: DataBase,
) -> () {

    let mut rooms = db.room_store.lock().await;
    if let Some(room) = find_in_store_mut!(rooms, id == room_id) {
        // Search for existing vote by this user
        if let Some(v) = room.votes.iter_mut().find(|v| v.voter_uuid == new_vote.voter_uuid) {
            v.value = new_vote.value;
            v.label = new_vote.label;
        } else {
            room.votes.push(new_vote);
        }
        // Notify clients
        let _ = publish_room_refresh(&db, room_id, room).await;
    }
}


// Toggle vote visibility for a room (show/hide values)
pub async fn toggle_visibility(room_id: Uuid, db: DataBase) -> () {
    let mut rooms = db.room_store.lock().await;
    if let Some(room) = find_in_store_mut!(rooms, id == room_id) {
        room.visible = !room.visible;
        // Notify clients
        let _ = publish_room_refresh(&db, room_id, room).await;
    }
}

// Clear all votes from a room
pub async fn clear_votes(room_id: Uuid, db: DataBase) -> () {
    let mut rooms = db.room_store.lock().await;
    if let Some(room) = find_in_store_mut!(rooms, id == room_id) {
        room.votes.clear();
        // Notify clients
        let _ = publish_room_refresh(&db, room_id, room).await;
    }
}