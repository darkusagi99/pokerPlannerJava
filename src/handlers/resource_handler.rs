use actix_web::{HttpResponse, Responder};

// Handler to serve resources
pub(crate) async fn get_resource(filename: &str, content_type: &str) -> impl Responder {
    let file_path: String = "resources/".to_owned() + filename;
    match std::fs::read_to_string(file_path) {
        Ok(contents) => HttpResponse::Ok()
            .content_type(content_type.to_owned() + "; charset=utf-8")
            .body(contents),
        Err(err) => {
            eprintln!("Failed to read resources/{filename}: {err}");
            HttpResponse::InternalServerError()
                .content_type("text/plain; charset=utf-8")
                .body("{filename} not found. Place it under resources")
        }
    }
}