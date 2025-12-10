use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone)]
pub struct Vote {
    pub voter_uuid: Uuid,
    pub value: f32,
    pub label: String,
    pub voter_name: String
}

#[derive(Deserialize)]
pub struct WsMessage {
    pub voter_uuid: String,
    pub value: f32,
    pub visibility_toggle: bool,
    pub clear_all: bool
}