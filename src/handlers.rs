use actix_web::{web, HttpResponse};

use uuid::Uuid;
use serde_json::json;
use crate::datastore::DataBase;
use crate::user::User;

pub async fn create_user(name: web::Json<String>, db: web::Data<DataBase>) -> HttpResponse {
    let name = name.into_inner();

    // Work with the user store under a single lock
    let mut store = db.user_store.lock().await;

    // Check if user already exists
    if store.iter().any(|u| u.name == name) {
        return HttpResponse::Conflict().json(json!({ "error": "User already exists" }));
    }

    // Create and add user to store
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

pub async fn get_user(item_id: web::Path<Uuid>, db: web::Data<DataBase>) -> HttpResponse {
    let id = *item_id;
    let store = db.user_store.lock().await;
    if let Some(user) = store.iter().find(|u| u.id == id).cloned() {
        HttpResponse::Ok().json(user)
    } else {
        HttpResponse::NotFound().json(json!({ "error": "User not found" }))
    }
}

pub async fn update_user(item_id: web::Path<Uuid>, item: web::Json<User>) -> HttpResponse {
    let mut updated_item = item.into_inner();
    updated_item.id = *item_id;
    HttpResponse::Ok().json(updated_item)
}

pub async fn delete_user(item_id: web::Path<Uuid>) -> HttpResponse {
    HttpResponse::Ok().json(json!({ "deleted": item_id.to_string() }))
}