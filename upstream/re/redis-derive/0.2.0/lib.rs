use redis_derive::{FromRedisValue, ToRedisArgs};

#[derive(FromRedisValue, ToRedisArgs)]
pub struct Record {
    #[redis(rename = "record_id")]
    pub id: u32,
}

#[derive(FromRedisValue, ToRedisArgs)]
#[redis(rename_all = "snake_case")]
pub enum State {
    NotReady,
    Ready,
}
