use msgpacker::{Packable, Unpackable, UnpackableBorrowed};
use msgpacker_derive::{MsgPacker, MsgPackerBorrowed, MsgUnpackerBorrowed};

#[derive(Debug, PartialEq, MsgPacker)]
pub struct Packet {
    pub version: u16,
    #[msgpacker(binary)]
    pub payload: Vec<u8>,
}

#[derive(Debug, PartialEq, MsgPackerBorrowed)]
pub struct BorrowedPacket<'data> {
    pub version: u16,
    #[msgpacker(binary)]
    pub payload: &'data [u8],
}

#[derive(Debug, PartialEq, MsgUnpackerBorrowed)]
pub struct UnpackOnly<'data> {
    pub version: u16,
    #[msgpacker(binary)]
    pub payload: &'data [u8],
}

pub fn exercise() -> Result<(), msgpacker::Error> {
    let value = Packet {
        version: 4,
        payload: vec![1, 2],
    };
    let bytes = value.pack_to_vec();
    assert_eq!(Packet::unpack(&bytes)?, value);
    assert_eq!(Packet::unpack_iter(bytes.iter().copied())?.1, value);
    assert_eq!(
        BorrowedPacket::unpack(&bytes)?,
        BorrowedPacket {
            version: value.version,
            payload: &value.payload,
        },
    );
    assert_eq!(UnpackOnly::unpack(&bytes)?.payload, &[1, 2]);
    assert_eq!(
        BorrowedPacket {
            version: value.version,
            payload: &value.payload,
        }
        .pack_to_vec(),
        bytes,
    );
    Ok(())
}
