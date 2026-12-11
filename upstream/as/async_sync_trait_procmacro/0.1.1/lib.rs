use async_sync_trait_procmacro::{async_sync_trait, no_sync};
use std::ops::DerefMut;
use tokio::runtime::Runtime;

#[async_sync_trait(?Send)]
pub trait Counter {
    async fn next(&self, step: u8) -> u8;

    #[no_sync]
    async fn reset(&self);
}

pub struct Value;

#[async_sync_trait(?Send)]
impl Counter for Value {
    async fn next(&self, step: u8) -> u8 {
        step
    }

    #[no_sync]
    async fn reset(&self) {}

    fn get_runtime(&self) -> Box<dyn DerefMut<Target = Runtime> + '_> {
        Box::new(Box::new(
            tokio::runtime::Builder::new_current_thread()
                .build()
                .expect("local runtime"),
        ))
    }
}
