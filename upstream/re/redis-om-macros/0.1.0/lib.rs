use redis_om_macros::{HashModel, JsonModel, RedisModel, RedisTransportValue, StreamModel};

#[derive(RedisModel)]
#[redis(prefix_key = "sessions")]
pub struct Session {
    #[redis(primary_key)]
    pub key: String,
}

#[derive(HashModel)]
pub struct HashEntry {
    #[redis(primary_key)]
    pub id: String,
}

#[derive(JsonModel, serde::Serialize, serde::Deserialize)]
pub struct JsonEntry {
    #[redis(primary_key)]
    pub id: String,
}

#[derive(StreamModel)]
pub struct Event {
    pub name: String,
}

#[derive(RedisTransportValue)]
pub struct Payload {
    pub name: String,
}
