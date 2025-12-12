use actix_web::{web, HttpResponse};
use crate::datastore::datastore::DataBase;
use crate::objects::card::Card;
use uuid::Uuid;
use crate::find_in_store;

pub fn init_cards() -> Vec<Card> {

    // Fixed Planning Poker card set
    // Numeric: 0, 0.5, 1, 2, 3, 5, 8, 13, 20, 40, 100
    // Specials (use value negatives values for special values): ?, ∞, ☕
    let mut cards: Vec<Card> = Vec::new();

    let numeric: &[(f32, &str)] = &[
        (0.0, "0"),
        (0.5, "0,5"),
        (1.0, "1"),
        (2.0, "2"),
        (3.0, "3"),
        (5.0, "5"),
        (8.0, "8"),
        (13.0, "13"),
        (20.0, "20"),
        (40.0, "40"),
        (100.0, "100"),
        (-1.0, "?"),
        (-2.0, "∞"),
        (-3.0, "☕"),
    ];

    for (value, label) in numeric {
        cards.push(Card { id: Uuid::new_v4(), value: *value, label: label.to_string() });
    }

    cards
}

// Return datastore cards
pub async fn get_cards(db: web::Data<DataBase>) -> HttpResponse {
    HttpResponse::Ok().json(db.cards.lock().await.clone())
}


// Return datastore cards
pub async fn get_card_label(card_value : f32, db: &DataBase) -> String {

    let store = db.cards.lock().await;
    if let Some(card) = find_in_store!(store, value == card_value, cloned) {
        card.label.clone()
    } else {
        "".to_string()
    }
}