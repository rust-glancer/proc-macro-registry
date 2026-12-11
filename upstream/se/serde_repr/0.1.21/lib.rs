use serde_alias as serde;
use serde_repr::{Deserialize_repr as ReadCode, Serialize_repr as WriteCode};

#[derive(Debug, PartialEq, ReadCode, WriteCode)]
#[repr(i8, align(4))]
pub enum WireCode {
    Ack = -2,
    Retry,
    #[serde(rename = "ignored", other)]
    Other = 127,
}

#[derive(WriteCode)]
#[repr(u8)]
pub enum WriteOnly {
    Ack,
}

#[derive(ReadCode)]
#[repr(u16)]
pub enum ReadOnly {
    Ack,
}

#[test]
fn callers_can_use_the_serde_traits() {
    fn can_serialize<T: serde::Serialize>() {}
    fn can_deserialize<T: for<'de> serde::Deserialize<'de>>() {}

    can_serialize::<WireCode>();
    can_deserialize::<WireCode>();
    can_serialize::<WriteOnly>();
    can_deserialize::<ReadOnly>();
}

#[test]
fn unmatched_integers_use_the_fallback_variant() {
    use serde::Deserialize;
    use serde::de::value::{Error, I8Deserializer, U16Deserializer};

    assert_eq!(
        WireCode::deserialize(I8Deserializer::<Error>::new(-1)).unwrap(),
        WireCode::Retry,
    );
    assert_eq!(
        WireCode::deserialize(I8Deserializer::<Error>::new(19)).unwrap(),
        WireCode::Other,
    );
    assert!(ReadOnly::deserialize(U16Deserializer::<Error>::new(19)).is_err());
}

#[cfg(feature = "check-negative")]
#[test]
fn each_derive_only_adds_its_own_trait() {
    fn needs_serialize<T: serde::Serialize>() {}
    fn needs_deserialize<T: for<'de> serde::Deserialize<'de>>() {}

    needs_deserialize::<WriteOnly>(); // expected-error E0277
    needs_serialize::<ReadOnly>(); // expected-error E0277
}
