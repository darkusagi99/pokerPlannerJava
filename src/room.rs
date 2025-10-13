use serde::{Serialize, Deserialize};
use uuid::Uuid;
use crate::vote::Vote;

#[derive(Serialize, Deserialize, Clone)]
pub struct Room {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub visible: bool,
    pub votes : Vec<Vote>
}