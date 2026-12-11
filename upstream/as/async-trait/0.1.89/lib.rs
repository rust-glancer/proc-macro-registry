use std::{future, rc::Rc};

use async_trait::async_trait;

#[async_trait(?Send)]
pub trait ReadLocal {
    async fn read(&self) -> Rc<str>;
}

#[async_trait(?Send)]
impl ReadLocal for Rc<str> {
    async fn read(&self) -> Rc<str> {
        future::ready(self.clone()).await
    }
}

pub async fn read_from_trait_object(reader: &dyn ReadLocal) -> Rc<str> {
    reader.read().await
}

#[async_trait]
pub trait ReadShared {
    async fn ready(&self) -> u32;
}

#[async_trait]
impl ReadShared for u32 {
    async fn ready(&self) -> u32 {
        *self
    }
}

pub fn shared_future(reader: &dyn ReadShared) -> impl Future<Output = u32> + Send + '_ {
    reader.ready()
}
