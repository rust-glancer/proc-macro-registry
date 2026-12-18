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

#[async_trait]
pub trait ReadBytes {
    async fn copy(&self, data: &[u8], limit: usize, target: &mut Vec<u8>);

    async fn length(&self, data: &[u8]) -> usize {
        data.len()
    }
}

#[async_trait]
impl ReadBytes for Shared<u32> {
    async fn copy(&self, data: &[u8], limit: usize, target: &mut Vec<u8>) {
        let count = self.length(data).await.min(limit);
        target.extend_from_slice(&data[..count]);
    }
}

pub async fn copy_bytes(reader: &Shared<u32>, data: &[u8], out: &mut Vec<u8>) {
    reader.copy(data, 4, out).await;
}

#[async_trait]
pub trait Decode: Sized {
    async fn decode<T: Iterator<Item = u8> + Send>(source: &mut T) -> Option<Self>;
}

#[async_trait]
impl Decode for Shared<u8> {
    async fn decode<T: Iterator<Item = u8> + Send>(source: &mut T) -> Option<Shared<u8>> {
        source.next().map(Shared)
    }
}

pub fn decode_byte(
    input: &mut (impl Iterator<Item = u8> + Send),
) -> impl Future<Output = Option<Shared<u8>>> + Send + '_ {
    Shared::decode(input)
}

#[async_trait]
pub trait Table {
    async fn scan(
        &self,
        session: &dyn std::any::Any,
        columns: Option<&[usize]>,
        filters: &[String],
        limit: Option<usize>,
    ) -> u32;
}

pub fn scan<'a>(
    table: &'a dyn Table,
    session: &'a dyn std::any::Any,
    columns: &'a [usize],
) -> impl Future<Output = u32> + Send + 'a {
    table.scan(session, Some(columns), &[], None)
}
