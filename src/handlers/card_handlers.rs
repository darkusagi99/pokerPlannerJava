use actix_web::{web, HttpResponse};
use crate::datastore::datastore::DataBase;
use crate::objects::card::Card;
use uuid::Uuid;

pub fn init_cards() -> Vec<Card> {

    // Fixed Planning Poker card set
    // Numeric: 0, 0.5, 1, 2, 3, 5, 8, 13, 20, 40, 100
    // Specials (use value = -1.0 as undefined value): ?, ∞, ☕
    let mut cards: Vec<Card> = Vec::new();

    let numeric: &[(f32, &str)] = &[
        (0.0, "0"),
        (0.5, "1/2"),
        (1.0, "1"),
        (2.0, "2"),
        (3.0, "3"),
        (5.0, "5"),
        (8.0, "8"),
        (13.0, "13"),
        (20.0, "20"),
        (40.0, "40"),
        (100.0, "100"),
    ];

    for (value, label) in numeric {
        cards.push(Card { id: Uuid::new_v4(), value: *value, label: label.to_string() });
    }

    let specials: &[(&str, &str)] = &[
        ("?", "?"),
        ("∞", "Infinity"),
        ("☕", "Coffee"),
    ];

    for (symbol, label) in specials {
        cards.push(Card { id: Uuid::new_v4(), value: -1.0, label: symbol.to_string() });
    }

    return cards;
}

// Return datastore cards
pub async fn get_cards(db: web::Data<DataBase>) -> HttpResponse {
    HttpResponse::Ok().json(db.cards.lock().await.clone())
}