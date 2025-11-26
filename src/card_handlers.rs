use actix_web::{web, HttpResponse};
use crate::datastore::DataBase;

pub async fn get_cards(db: web::Data<DataBase>) -> HttpResponse {
    HttpResponse::Ok().json(db.room_store.lock().await.clone())
}