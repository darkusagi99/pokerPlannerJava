mod room;
mod vote;
mod user;
mod datastore;
mod user_handlers;
mod room_handlers;

use actix_web::{web, App, HttpServer, Responder};

// Hello world responder
async fn hello() -> impl Responder {
    "Hello, world! - Web Version"
}

// Main of application
#[actix_web::main]
async fn main() -> std::io::Result<()> {

    let db = datastore::init_db();

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(db.clone()))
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
            )
    })
        .bind("127.0.0.1:8080")?
        .run()
        .await
}
