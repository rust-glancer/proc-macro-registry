use bolt_proto_derive::bolt_structure;
use bytes::{Buf, Bytes};

pub mod error {
    pub type SerializeResult<T> = Result<T, Box<dyn std::error::Error>>;
    pub type DeserializeResult<T> = Result<T, Box<dyn std::error::Error>>;
}

pub mod serialization {
    use std::panic::UnwindSafe;

    use bytes::{Buf, Bytes};

    use crate::error::{DeserializeResult, SerializeResult};

    pub trait BoltValue: Sized {
        fn marker(&self) -> SerializeResult<u8>;
        fn serialize(self) -> SerializeResult<Bytes>;
        fn deserialize<B: Buf + UnwindSafe>(bytes: B) -> DeserializeResult<(Self, B)>;
    }

    pub trait BoltStructure: BoltValue {
        fn signature(&self) -> u8;
    }
}

pub struct Value(i64);

impl Value {
    fn serialize(self) -> error::SerializeResult<Bytes> {
        Ok(Bytes::copy_from_slice(&self.0.to_be_bytes()))
    }

    fn deserialize<B: Buf>(mut bytes: B) -> error::DeserializeResult<(Self, B)> {
        Ok((Self(bytes.get_i64()), bytes))
    }
}

impl From<i64> for Value {
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<Value> for i64 {
    fn from(value: Value) -> Self {
        value.0
    }
}

const SIGNATURE_POINT: u8 = 0x5a;

#[bolt_structure(SIGNATURE_POINT)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

pub fn encode(value: Point) -> error::SerializeResult<Bytes> {
    serialization::BoltValue::serialize(value)
}
