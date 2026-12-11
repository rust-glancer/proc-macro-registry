use encdec::{Decode, DecodeOwned, Encode};

#[derive(Encode, Decode)]
pub struct Message {
    pub code: u8,
    pub count: u16,
}

#[derive(DecodeOwned)]
pub struct Owned(pub u8);

#[derive(Clone, Copy, Encode, Decode)]
#[repr(u16)]
pub enum Code {
    Hello = 1,
    Goodbye = 2,
}

pub fn message_round_trip(message: &Message, buffer: &mut [u8]) -> Result<Message, encdec::Error> {
    let length = message.encode(buffer)?;
    Message::decode(&buffer[..length]).map(|(decoded, _)| decoded)
}

pub fn decode_owned(buffer: &[u8]) -> Result<(Owned, Code), encdec::Error> {
    let (owned, offset) = Owned::decode_owned(buffer)?;
    let (code, _) = Code::decode_owned(&buffer[offset..])?;
    Ok((owned, code))
}
