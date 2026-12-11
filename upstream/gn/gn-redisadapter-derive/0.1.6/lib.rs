use gn_redisadapter_derive::{RedisIdentifiable, RedisInsertWriter, RedisOutputReader};

#[derive(RedisIdentifiable, RedisInsertWriter)]
#[name("rooms")]
#[single_instance(true)]
pub struct Room {
    pub players: u32,
}

#[derive(RedisOutputReader)]
pub struct OutputRoom {
    #[uuid]
    pub id: String,
    pub players: u32,
}
