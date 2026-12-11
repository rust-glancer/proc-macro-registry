use knuffel::{Decode, DecodeScalar, Error};

#[derive(DecodeScalar)]
pub enum Mode {
    ReadOnly,
    ReadWrite,
}

#[derive(Decode)]
#[knuffel(span_type = knuffel::span::Span)]
pub struct Worker {
    #[knuffel(argument)]
    pub mode: Mode,
}

#[derive(Decode)]
#[knuffel(span_type = knuffel::span::Span)]
pub struct Config {
    #[knuffel(children(name = "worker"))]
    pub workers: Vec<Worker>,
}

pub fn config(input: &str) -> Result<Config, Error> {
    knuffel::parse("fixture.kdl", input)
}
