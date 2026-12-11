#![feature(coroutines)]

use std::convert::Infallible;

use stream_future::{stream, try_stream};

#[stream(u8)]
pub async fn produce() -> u32 {
    yield 5;
    7
}

#[try_stream(u8)]
pub async fn try_produce() -> Result<u32, Infallible> {
    yield 5;
    Ok(7)
}

#[stream(u8, lifetime = 'a)]
pub async fn compute<'a>(text: &'a str) -> usize {
    yield 5;
    async { text.len() }.await
}
