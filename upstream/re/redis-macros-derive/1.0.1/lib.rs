use redis_macros::{FromRedisValue, ToRedisArgs};
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize, FromRedisValue, ToRedisArgs)]
#[redis_serializer(serde_json)]
pub struct Entry<T>(pub T)
where
    T: Clone;
