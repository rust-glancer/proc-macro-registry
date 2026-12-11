use ensicoin_serializer::{Deserialize, Deserializer, Serialize};

#[derive(ensicoin_serializer_derive::Serialize, ensicoin_serializer_derive::Deserialize)]
pub struct Record {
    count: u32,
    flag: u8,
}

pub fn verify() -> ensicoin_serializer::Result<()> {
    let bytes = Record { count: 12, flag: 1 }.serialize();
    let decoded = Record::deserialize(&mut Deserializer::new(bytes::BytesMut::from(&bytes[..])))?;
    assert_eq!(decoded.count, 12);
    assert_eq!(decoded.flag, 1);
    Ok(())
}
