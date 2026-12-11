use async_trait_with_sync::async_trait;

#[async_trait(?Send + Sync)]
pub trait Reader {
    async fn read(&self) -> usize;
}

pub struct Buffer(pub Vec<u8>);

#[async_trait(?Send + Sync)]
impl Reader for Buffer {
    async fn read(&self) -> usize {
        self.0.len()
    }
}
