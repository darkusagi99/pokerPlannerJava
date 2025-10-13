mod room;
mod vote;
mod user;
mod handlers;
mod datastore;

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
                    .route("/users", web::get().to(handlers::get_users))
            )
            .service(
                web::scope("/api")
                    .route("/users", web::post().to(handlers::create_user))
                    .route("/users", web::get().to(handlers::get_users))
                    .route("/users/{id}", web::get().to(handlers::get_user))
                    .route("/users/{id}", web::put().to(handlers::update_user))
                    .route("/users/{id}", web::delete().to(handlers::delete_user))
            )
    })
        .bind("127.0.0.1:8080")?
        .run()
        .await
}
