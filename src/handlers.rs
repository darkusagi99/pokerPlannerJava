use actix_web::{web, HttpResponse};

use uuid::Uuid;
use serde_json::json;
use crate::user::User;pub async fn create_item(item: web::Json<User>) -> HttpResponse {
    HttpResponse::Ok().json(item.into_inner())
}pub async fn get_users() -> HttpResponse {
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
}pub async fn get_user(item_id: web::Path<Uuid>) -> HttpResponse {
    let item = User {
        id: *item_id,
        name: String::from("Item 1"),
    };
    HttpResponse::Ok().json(item)
}pub async fn update_user(item_id: web::Path<Uuid>, item: web::Json<User>) -> HttpResponse {
    let mut updated_item = item.into_inner();
    updated_item.id = *item_id;
    HttpResponse::Ok().json(updated_item)
}pub async fn delete_user(item_id: web::Path<Uuid>) -> HttpResponse {
    HttpResponse::Ok().json(json!({ "deleted": item_id.to_string() }))
}