use actix_web::{web, HttpResponse};

use uuid::Uuid;
use serde_json::json;
use crate::datastore::DataBase;
use crate::user::User;

pub async fn create_user(user: web::Json<User>, db:DataBase) -> HttpResponse {

    let mut store = db.lock().await;
    let mut new_user = user.into_inner();

    // Check if user already exists
    for curr_user in (store.user_store.lock().await.iter()) {
        if curr_user.name == new_user.name {
            HttpResponse::Conflict().json(json!({ "error": "User already exists" }));
        }
    }
    // Add user to store
    new_user.id = Uuid::new_v4();
    store.user_store.lock().await.push(new_user.clone());
    
    HttpResponse::Created().json(new_user)
}

pub async fn get_users() -> HttpResponse {
    let items = vec![
        User {
            id: Uuid::new_v4(),
            name: String::from("Item 1"),
        },
        User {
            id: Uuid::new_v4(),
            name: String::from("Item 2"),
        },
    ];
    HttpResponse::Ok().json(items)
}

pub async fn get_user(item_id: web::Path<Uuid>) -> HttpResponse {
    let item = User {
        id: *item_id,
        name: String::from("Item 1"),
    };
    HttpResponse::Ok().json(item)
}

pub async fn update_user(item_id: web::Path<Uuid>, item: web::Json<User>) -> HttpResponse {
    let mut updated_item = item.into_inner();
    updated_item.id = *item_id;
    HttpResponse::Ok().json(updated_item)
}

pub async fn delete_user(item_id: web::Path<Uuid>) -> HttpResponse {
    HttpResponse::Ok().json(json!({ "deleted": item_id.to_string() }))
}