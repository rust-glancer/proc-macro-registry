use neli::{neli_enum, FromBytes, FromBytesWithInput, Header, Size, ToBytes};

const REQUEST: u16 = 2;

#[neli_enum(serialized_type = "u16")]
pub enum Kind {
    Request = REQUEST,
    Reply = 3,
}

#[derive(Debug, Size, Header, FromBytes, ToBytes)]
pub struct Packet {
    kind: Kind,
    body: u8,
}

#[derive(Debug, FromBytesWithInput)]
pub struct Message {
    #[neli(input)]
    data: Vec<u8>,
}

pub fn signatures(packet: &Packet) -> (u16, usize, usize) {
    let code = u16::from(&packet.kind);
    (code, packet.unpadded_size(), Packet::header_size())
}

pub fn deserialize_message(bytes: &[u8], length: usize) -> Result<Message, neli::err::DeError> {
    Message::from_bytes_with_input(&mut std::io::Cursor::new(bytes), length)
}

#[derive(Debug, FromBytes)]
pub struct Pair<A, B>(A, B);

pub fn deserialize_pair(bytes: &[u8]) -> Result<Pair<u8, u8>, neli::err::DeError> {
    Pair::from_bytes(&mut std::io::Cursor::new(bytes))
}
