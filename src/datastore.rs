use std::sync::{Arc, Mutex};
use crate::room::Room;
use crate::user::User;

pub struct DataStore {
    pub user_store: Arc<Mutex<Vec< User >>>,
    pub room_store: Arc<Mutex<Vec< Room >>>,
}


pub type DataBase = Arc<Mutex<DataStore>>;

pub fn init_db() -> DataBase {
    Arc::new(Mutex::new(DataStore {
        user_store: Arc::new(Mutex::new(Vec::new())),
        room_store: Arc::new(Mutex::new(Vec::new())),
    }))
}