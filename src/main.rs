mod room;
mod vote;
mod user;
mod handlers;

use actix_web::{web, App, HttpServer, Responder};

// Hello world responder
async fn hello() -> impl Responder {
    "Hello, world! - Web Version"
}

// Main of application
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(hello))
    })
        .bind("127.0.0.1:8080")?
        .run()
        .await
}
