use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone)]
pub struct Card {
    pub id: Uuid,
    pub value: f32,
    pub label: String
}