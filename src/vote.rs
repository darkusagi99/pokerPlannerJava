use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone)]
pub struct Vote {
    pub id: Uuid,
    pub voter_uuid: String,
    pub value: f32
}