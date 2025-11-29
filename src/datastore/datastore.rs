use std::sync::Arc;
use std::collections::HashMap;
use crate::objects::room::Room;
use crate::objects::user::User;
use tokio::sync::{Mutex, broadcast};
use uuid::Uuid;

pub struct DataStore {
    // Users
    pub user_store: Arc<Mutex<Vec<User>>>,
    // Rooms
    pub room_store: Arc<Mutex<Vec<Room>>>,
    // WebSocket broadcasters per room
    pub room_broadcasts: Arc<Mutex<HashMap<Uuid, broadcast::Sender<String>>>>,
}


pub type DataBase = Arc<DataStore>;

pub fn init_db() -> DataBase {
    Arc::new(DataStore {
        user_store: Arc::new(Mutex::new(Vec::new())),
        room_store: Arc::new(Mutex::new(Vec::new())),
        room_broadcasts: Arc::new(Mutex::new(HashMap::new())),
    })
}