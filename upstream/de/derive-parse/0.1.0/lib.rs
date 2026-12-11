use derive_parse::{IntoParser, Parser};
use std::io::Read;
use wasm_reader_traits::ParseResult;

#[derive(Parser)]
pub enum Either<A, B> {
    First(A),
    Second(B),
}

#[derive(IntoParser)]
pub enum Origins {
    First(Result<u8, ()>),
    Second(Result<u8, ()>),
}
