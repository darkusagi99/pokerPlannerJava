use actix_web::{web, HttpResponse};

use uuid::Uuid;
use serde_json::json;
use crate::datastore::datastore::DataBase;
use crate::objects::user::User;
use crate::{find_in_store, find_in_store_mut};

pub async fn create_user(name: web::Json<String>, db: web::Data<DataBase>) -> HttpResponse {
    let name = name.into_inner();

    // Work with the user datastore under a single lock
    let mut store = db.user_store.lock().await;

    // Check if user already exists
    if store.iter().any(|u| u.name == name) {
        return HttpResponse::Conflict().json(json!({ "error": "User already exists" }));
    }

    // Create and add user to datastore
    let new_user = User {
        id: Uuid::new_v4(),
        name,
    };
    store.push(new_user.clone());

    HttpResponse::Created().json(new_user)
}

pub async fn get_users(db: web::Data<DataBase>) -> HttpResponse {
    HttpResponse::Ok().json(db.user_store.lock().await.clone())
}

pub async fn get_user(user_id: web::Path<Uuid>, db: web::Data<DataBase>) -> HttpResponse {
    let id = *user_id;
    let store = db.user_store.lock().await;
    if let Some(user) = find_in_store!(store, id == id, cloned) {
        HttpResponse::Ok().json(user)
    } else {
        HttpResponse::NotFound().json(json!({ "error": "User not found" }))
    }
}

pub async fn get_username(user_id: Uuid, db: &DataBase) -> String {
    let store = db.user_store.lock().await;
    if let Some(user) = find_in_store!(store, id == user_id, cloned) {
        user.name.clone()
    } else {
        "".to_string()
    }
}

pub async fn update_user(user_id: web::Path<Uuid>, new_name: web::Json<String>, db: web::Data<DataBase>) -> HttpResponse {
    let new_name = new_name.into_inner();
    let id = *user_id;

    // Work with the user datastore under a single mutable lock
    let mut store = db.user_store.lock().await;

    // Check if desired name already exists for another user
    if store.iter().any(|u| u.name == new_name) {
        return HttpResponse::Conflict().json(json!({ "error": "User already exists" }));
    }

    // Find the user by id and update in place
    if let Some(user) = find_in_store_mut!(store, id == id) {
        user.name = new_name;
        return HttpResponse::Ok().json(user.clone());
    }

    // If user not found
    HttpResponse::NotFound().json(json!({ "error": "User not found" }))
}

pub async fn delete_user(user_id: web::Path<Uuid>, db: web::Data<DataBase>) -> HttpResponse {
    let id = *user_id;

    // Acquire a mutable lock and remove the user if present
    let mut store = db.user_store.lock().await;
    if let Some(pos) = store.iter().position(|u| u.id == id) {
        store.remove(pos);
        HttpResponse::Ok().json(json!({ "deleted": id.to_string() }))
    } else {
        HttpResponse::NotFound().json(json!({ "error": "User not found" }))
    }
}