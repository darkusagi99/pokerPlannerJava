mod datastore;
mod handlers;
mod objects;

use crate::datastore::datastore::init_db;
use actix_web::{web, App, HttpServer};
use handlers::{card_handlers, resource_handler, room_handlers, user_handlers, websocket_handler};
use crate::handlers::card_handlers::init_cards;

// Main of application - define the routes for the web server
#[actix_web::main]
async fn main() -> std::io::Result<()> {

    let db = init_db();

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(db.clone()))
            // Serve HTTP pages
            .route("/", web::get().to(|| async { resource_handler::get_resource("index.html", "text/html").await }))
            .route("/room/{id}", web::get().to(|| async { resource_handler::get_resource("room.html", "text/html").await }))
            // Static assets for HTML pages
            .route("/assets/index.js", web::get().to(|| async { resource_handler::get_resource("index.js", "application/javascript").await }))
            .route("/assets/room.js", web::get().to(|| async { resource_handler::get_resource("room.js", "application/javascript").await }))
            .route("/assets/script.js", web::get().to(|| async { resource_handler::get_resource("script.js", "application/javascript").await }))
            .route("/assets/style.css", web::get().to(|| async { resource_handler::get_resource("style.css", "text/css").await }))
            // WebSocket endpoint for room updates
            .route("/ws/room/{id}", web::get().to(websocket_handler::ws_room))
            .service(
                web::scope("/api")
                    // Users routes
                    .route("/users", web::get().to(user_handlers::get_users))
                    .route("/users", web::post().to(user_handlers::create_user))
                    .route("/users/{id}", web::get().to(user_handlers::get_user))
                    .route("/users/{id}", web::put().to(user_handlers::update_user))
                    .route("/users/{id}", web::delete().to(user_handlers::delete_user))
                    // Room routes
                    .route("/room", web::get().to(room_handlers::get_rooms))
                    .route("/room", web::post().to(room_handlers::create_room))
                    .route("/room/{id}", web::get().to(room_handlers::get_room))
                    .route("/room/{id}", web::put().to(room_handlers::update_room))
                    .route("/room/{id}", web::delete().to(room_handlers::delete_room))
                    // Cards
                    .route("/cards", web::get().to(card_handlers::get_cards))
                    // Votes routes
                    .route("/room/{id}/vote", web::post().to(room_handlers::add_or_update_vote))
                    .route("/room/{id}/votes", web::delete().to(room_handlers::clear_votes))
                    .route("/room/{id}/visibility/toggle", web::post().to(room_handlers::toggle_visibility))


            )
    })
        .bind("0.0.0.0:8080")?
        .run()
        .await
}
