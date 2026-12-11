#[async_trait_sync::async_trait(+Sync)]
pub trait Counter {
    async fn next(&self, step: u8) -> u8;
}

pub struct Value;

#[async_trait_sync::async_trait(+Sync)]
impl Counter for Value {
    async fn next(&self, step: u8) -> u8 {
        step + 1
    }
}

#[async_trait_sync::async_trait]
pub trait Reset {
    async fn reset(&self);
    async fn value(&self) -> u8;
}
