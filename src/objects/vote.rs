use serde::{Serialize, Deserialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Clone)]
pub struct Vote {
    pub id: Uuid,
    pub voter_uuid: String,
    pub value: f32,
    //pub voter_name: String
}

#[derive(Deserialize)]
pub struct NewVote {
    pub voter_uuid: String,
    pub value: f32,
}