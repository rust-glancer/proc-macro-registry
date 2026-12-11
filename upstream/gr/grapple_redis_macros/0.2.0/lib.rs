#[derive(serde::Deserialize, grapple_redis_macros::FromRedisValue)]
pub struct User {
    pub id: u32,
}
