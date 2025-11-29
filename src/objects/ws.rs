use std::time::Instant;
use uuid::Uuid;
use crate::datastore::datastore::DataBase;

pub struct RoomWs {
    pub room_id: Uuid,
    pub db: DataBase,
    pub hb: Instant,
}