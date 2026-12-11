use native_db::{native_db, KeyAttributes, ToKey};
use native_model::{native_model, Model};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
#[native_model(id = 1, version = 1)]
#[native_db]
pub struct Entry {
    #[primary_key]
    pub id: u32,
    #[secondary_key(unique)]
    pub email: String,
    #[secondary_key(optional)]
    pub nickname: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[native_model(id = 2, version = 1)]
#[native_db(primary_key(id_key -> u32), secondary_key(email_key -> Option<String>, optional))]
pub struct ComputedEntry {
    pub id: u32,
    pub email: Option<String>,
}

impl ComputedEntry {
    pub fn id_key(&self) -> u32 {
        self.id
    }

    pub fn email_key(&self) -> Option<String> {
        self.email.clone()
    }
}

#[derive(KeyAttributes)]
pub struct KeyHelpers {
    #[primary_key]
    pub id: u32,
    #[secondary_key(unique, optional)]
    pub email: Option<String>,
}

pub fn keys() {
    use native_db::db_type::ToKeyDefinition as _;
    let _ = EntryKey::email.key_definition();
    let _ = ComputedEntryKey::email_key.key_definition();
}
