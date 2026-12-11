//! Declaration order and explicit representations control the little-endian stream.

use le_stream::{FromLeStream, ToLeStream};

#[derive(Debug, PartialEq, FromLeStream, ToLeStream)]
pub struct Packet<T> {
    pub code: u16,
    pub body: T,
    pub count: u8,
}

#[derive(Debug, PartialEq, FromLeStream, ToLeStream)]
#[repr(u16)]
pub enum Value {
    Empty = 0,
    Counter(u16) = 0x1122,
}

#[test]
fn written_bytes_follow_field_and_discriminant_order() {
    let bytes: Vec<_> = Packet {
        code: 0x4321,
        body: 0x12u8,
        count: 0x34,
    }
    .to_le_stream()
    .collect();
    assert_eq!(bytes, [0x21, 0x43, 0x12, 0x34]);
    assert_eq!(
        Packet::from_le_stream(bytes.into_iter()),
        Some(Packet {
            code: 0x4321,
            body: 0x12u8,
            count: 0x34,
        })
    );
    let encoded: Vec<_> = Value::Counter(0x4455).to_le_stream().collect();
    assert_eq!(encoded, [0x22, 0x11, 0x55, 0x44]);
    assert_eq!(
        Value::from_le_stream(encoded.into_iter()),
        Some(Value::Counter(0x4455))
    );
}
