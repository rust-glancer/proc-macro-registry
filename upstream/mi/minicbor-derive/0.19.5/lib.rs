use minicbor::{CborLen, Decode, Encode};

#[derive(CborLen, Decode, Encode)]
#[cbor(map)]
pub struct Packet {
    #[cbor(n(0), with = "minicbor::bytes")]
    pub body: [u8; 2],
    #[cbor(skip)]
    pub cached: bool,
}

#[derive(CborLen, Decode, Encode)]
pub enum Status {
    #[n(0)]
    Ready,
    #[n(1)]
    Busy,
}

#[derive(CborLen, Decode, Encode)]
#[cbor(transparent)]
pub struct Id(pub u8);

pub fn write<W: minicbor::encode::Write>(
    packet: &Packet,
    out: W,
) -> Result<(), minicbor::encode::Error<W::Error>> {
    minicbor::encode(packet, out)
}

pub fn read(input: &[u8]) -> Result<Status, minicbor::decode::Error> {
    minicbor::decode(input)
}

pub fn id_len(id: &Id) -> usize {
    minicbor::len(id)
}

#[derive(CborLen, Encode)]
pub struct Message<'a> {
    #[n(0)]
    pub name: &'a str,
}

pub fn message_len(message: &Message<'_>) -> usize {
    minicbor::len(message)
}
