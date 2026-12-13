use std::{future, rc::Rc};

use async_trait::async_trait;

#[async_trait(?Send)]
pub trait ReadLocal {
    async fn read(&self) -> Rc<str>;
    async fn clear(&mut self);
}

#[async_trait(?Send)]
impl ReadLocal for Rc<str> {
    async fn read(&self) -> Rc<str> {
        future::ready(self.clone()).await
    }

    async fn clear(&mut self) {
        *self = Rc::from("");
    }
}

pub async fn read_from_trait_object(reader: &dyn ReadLocal) -> Rc<str> {
    reader.read().await
}

#[async_trait]
pub trait ReadShared<T = u32>: Send + Sync
where
    T: Send,
{
    type Value;
    fn current(&self) -> &Self::Value;
    async fn ready(&self) -> Self::Value;
    async fn update(&mut self, value: T)
    where
        Self: Sized;
}

pub struct Shared<T>(pub T);

#[async_trait]
impl<T: Copy> ReadShared<T> for Shared<T>
where
    T: Send + Sync,
{
    type Value = T;

    fn current(&self) -> &Self::Value {
        &self.0
    }

    async fn ready(&self) -> Self::Value {
        *self.current()
    }

    async fn update(&mut self, value: T)
    where
        Self: Sized,
    {
        self.0 = value;
    }
}

pub fn shared_future(
    reader: &dyn ReadShared<Value = u32>,
) -> impl Future<Output = u32> + Send + '_ {
    reader.ready()
}

pub fn update_future(reader: &mut Shared<u32>, value: u32) -> impl Future<Output = ()> + Send + '_ {
    reader.update(value)
}
