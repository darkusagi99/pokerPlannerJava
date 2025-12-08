use actix_web::{web, HttpResponse};

use crate::datastore::datastore::DataBase;
use crate::objects::room::Room;
pub(crate) use crate::objects::vote::{NewVote, Vote};
use serde_json::json;
use uuid::{uuid, Uuid};
use serde::Deserialize;
use crate::handlers::user_handlers::get_username;
use crate::handlers::websocket_handler::publish_room_refresh;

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
    if let Some(room) = store.iter().find(|u| u.id == id).cloned() {
        HttpResponse::Ok().json(room)
    } else {
        HttpResponse::NotFound().json(json!({ "error": "Room not found" }))
    }
}

pub async fn update_room(room_id: web::Path<Uuid>, new_name: web::Json<String>, db: web::Data<DataBase>) -> HttpResponse {
    let new_name = new_name.into_inner();
    let id = *room_id;

    // Work with the user datastore under a single mutable lock
    let mut store = db.room_store.lock().await;

    // Check if desired name already exists for another user
    if store.iter().any(|u| u.name == new_name) {
        return HttpResponse::Conflict().json(json!({ "error": "Room with the same name already exists" }));
    }

    // Find the user by id and update in place
    if let Some(room) = store.iter_mut().find(|u| u.id == id) {
        room.name = new_name;
        return HttpResponse::Ok().json(room.clone());
    }

    // If user not found
    HttpResponse::NotFound().json(json!({ "error": "Room not found" }))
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

// Add or update a vote for a given room and user
pub async fn add_or_update_vote(
    room_id: web::Path<Uuid>,
    payload: web::Json<NewVote>,
    db: web::Data<DataBase>,
) -> HttpResponse {
    let rid = *room_id;
    let NewVote { voter_uuid, value } = payload.into_inner();

    let mut rooms = db.room_store.lock().await;
    if let Some(room) = rooms.iter_mut().find(|r| r.id == rid) {
        // Search for existing vote by this user
        let voter_uuid = Uuid::parse_str(&*voter_uuid).unwrap();
        if let Some(v) = room.votes.iter_mut().find(|v| v.voter_uuid == voter_uuid) {
            v.value = value;
        } else {
            let voter_name = get_username(voter_uuid, db.get_ref()).await;
            let vote = Vote { id: Uuid::new_v4(), voter_uuid, value, voter_name};
            room.votes.push(vote.clone());
        }

        // Notify clients
        let _ = publish_room_refresh(&db, rid, room).await;
        return HttpResponse::Ok().json("vote OK");
    }

    HttpResponse::NotFound().json(json!({ "error": "Room not found" }))
}

pub async fn update_vote(
    room_id: Uuid,
    payload: NewVote,
    db: DataBase,
) -> () {

    let mut rooms = db.room_store.lock().await;
    if let Some(room) = rooms.iter_mut().find(|r| r.id == room_id) {
        // Search for existing vote by this user
        if let Some(v) = room.votes.iter_mut().find(|v| v.voter_uuid.to_string() == payload.voter_uuid.to_string()) {
            v.value = payload.value;
        } else {
            let voter_uuid = payload.voter_uuid;
            let value = payload.value;
            //let vote = Vote { id: Uuid::new_v4(), voter_uuid, value };
            //room.votes.push(vote.clone());
        }
        // Notify clients
        let _ = publish_room_refresh(&db, room_id, room).await;
    }
}

// Clear all votes in a room
pub async fn clear_votes(room_id: web::Path<Uuid>, db: web::Data<DataBase>) -> HttpResponse {
    let id = *room_id;
    let mut rooms = db.room_store.lock().await;
    if let Some(room) = rooms.iter_mut().find(|r| r.id == id) {
        let cleared = room.votes.len();
        room.votes.clear();
        // Notify clients
        let _ = publish_room_refresh(&db, id, room).await;
        return HttpResponse::Ok().json(json!({ "cleared": cleared }));
    }
    HttpResponse::NotFound().json(json!({ "error": "Room not found" }))
}

// Toggle vote visibility for a room (show/hide values)
pub async fn toggle_visibility(room_id: web::Path<Uuid>, db: web::Data<DataBase>) -> HttpResponse {
    let id = *room_id;
    let mut rooms = db.room_store.lock().await;
    if let Some(room) = rooms.iter_mut().find(|r| r.id == id) {
        room.visible = !room.visible;
        // Notify clients
        let _ = publish_room_refresh(&db, id, room).await;
        return HttpResponse::Ok().json(json!({ "visible": room.visible }));
    }
    HttpResponse::NotFound().json(json!({ "error": "Room not found" }))
}

// Toggle vote visibility for a room (show/hide values)
pub async fn toggle_visibility_ws(room_id: Uuid, db: DataBase) -> () {
    let mut rooms = db.room_store.lock().await;
    if let Some(room) = rooms.iter_mut().find(|r| r.id == room_id) {
        room.visible = !room.visible;
        // Notify clients
        let _ = publish_room_refresh(&db, room_id, room).await;
    }
}


pub async fn clear_votes_ws(room_id: web::Path<Uuid>, db: web::Data<DataBase>) -> HttpResponse {
    let id = *room_id;
    let mut rooms = db.room_store.lock().await;
    if let Some(room) = rooms.iter_mut().find(|r| r.id == id) {
        let cleared = room.votes.len();
        room.votes.clear();
        // Notify clients
        let _ = publish_room_refresh(&db, id, room).await;
        return HttpResponse::Ok().json(json!({ "cleared": cleared }));
    }
    HttpResponse::NotFound().json(json!({ "error": "Room not found" }))
}