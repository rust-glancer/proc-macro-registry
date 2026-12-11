#![feature(coroutines)]

use futures_async_stream::{stream, stream_block, try_stream, try_stream_block};
use futures_core::Stream;
use std::io;

#[stream(item = u32, boxed)]
pub async fn values() {
    yield 5;
}

#[try_stream(ok = u32, error = io::Error, boxed_local)]
pub async fn fallible_values() {
    yield 6;
}

pub fn inline_values() -> impl Stream<Item = u32> {
    stream_block! {
        let value = std::future::ready(7).await;
        yield value;
    }
}

pub fn inline_fallible_values() -> impl Stream<Item = Result<u32, io::Error>> {
    try_stream_block! {
        let value = std::future::ready(Ok::<_, io::Error>(8)).await?;
        yield value;
    }
}

pub fn boxed_values() -> std::pin::Pin<Box<dyn Stream<Item = u32> + Send>> {
    values()
}

pub fn boxed_local_values() -> std::pin::Pin<Box<dyn Stream<Item = Result<u32, io::Error>>>> {
    fallible_values()
}

#[stream(item = u32)]
pub async fn ordinary() {
    yield 7;
}

pub fn ordinary_values() -> impl Stream<Item = u32> {
    ordinary()
}
