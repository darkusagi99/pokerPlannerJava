mod datastore;
mod handlers;
mod objects;

use actix_web::{web, App, HttpResponse, HttpServer, Responder};
use handlers::{card_handlers, room_handlers, user_handlers, websocket_handler};
use crate::datastore::datastore::init_db;

// Homepage handler to serve resources/index.html
async fn index_page() -> impl Responder {
    match std::fs::read_to_string("resources/index.html") {
        Ok(contents) => HttpResponse::Ok()
            .content_type("text/html; charset=utf-8")
            .body(contents),
        Err(err) => {
            eprintln!("Failed to read resources/index.html: {err}");
            HttpResponse::InternalServerError()
                .content_type("text/plain; charset=utf-8")
                .body("index.html not found. Place it under resources/index.html")
        }
    }
}

// Simple assets serving (CSS/JS) from resources folder
async fn asset_index_js() -> impl Responder {
    match std::fs::read_to_string("resources/index.js") {
        Ok(contents) => HttpResponse::Ok()
            .content_type("application/javascript; charset=utf-8")
            .body(contents),
        Err(err) => {
            eprintln!("Failed to read resources/index.js: {err}");
            HttpResponse::NotFound().finish()
        }
    }
}

async fn asset_room_js() -> impl Responder {
    match std::fs::read_to_string("resources/room.js") {
        Ok(contents) => HttpResponse::Ok()
            .content_type("application/javascript; charset=utf-8")
            .body(contents),
        Err(err) => {
            eprintln!("Failed to read resources/room.js: {err}");
            HttpResponse::NotFound().finish()
        }
    }
}

async fn asset_style() -> impl Responder {
    match std::fs::read_to_string("resources/style.css") {
        Ok(contents) => HttpResponse::Ok()
            .content_type("text/css; charset=utf-8")
            .body(contents),
        Err(err) => {
            eprintln!("Failed to read resources/style.css: {err}");
            HttpResponse::NotFound().finish()
        }
    }
}

async fn room_page() -> impl Responder {
    match std::fs::read_to_string("resources/room.html") {
        Ok(contents) => HttpResponse::Ok()
            .content_type("text/html; charset=utf-8")
            .body(contents),
        Err(err) => {
            eprintln!("Failed to read resources/index.html: {err}");
            HttpResponse::InternalServerError()
                .content_type("text/plain; charset=utf-8")
                .body("index.html not found. Place it under resources/index.html")
        }
    }
}

// Main of application
#[actix_web::main]
async fn main() -> std::io::Result<()> {

    let db = init_db();

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(db.clone()))
            // Serve a simple HTTP page at the root
            .route("/", web::get().to(index_page))
            .route("/room/{id}", web::get().to(room_page))
            // Static assets for HTML pages
            .route("/assets/index.js", web::get().to(asset_index_js))
            .route("/assets/room.js", web::get().to(asset_room_js))
            .route("/assets/style.css", web::get().to(asset_style))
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
