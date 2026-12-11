use std::io;

use futures_core::Stream;

pub fn literal_stream() -> impl Stream<Item = u8> {
    generated::stream! {
        yield 1u8;
        yield 2u8;
    }
}

pub fn literal_try_stream() -> impl Stream<Item = io::Result<u8>> {
    generated::try_stream! {
        yield 7u8;
    }
}

pub fn loop_stream(values: Vec<u8>) -> impl Stream<Item = u8> {
    generated::stream! {
        let values = values.into_iter();
        for value in values {
            yield value;
        }
    }
}

pub fn fallible_stream(input: io::Result<u8>) -> impl Stream<Item = io::Result<u8>> {
    generated::try_stream! {
        let value = input?;
        yield value;
    }
}

fn twice(value: u8) -> u8 {
    value.saturating_mul(2)
}

pub fn call_stream() -> impl Stream<Item = u8> {
    generated::stream! {
        yield twice(3);
    }
}

pub fn call_try_stream() -> impl Stream<Item = io::Result<u8>> {
    generated::try_stream! {
        yield twice(4);
    }
}
