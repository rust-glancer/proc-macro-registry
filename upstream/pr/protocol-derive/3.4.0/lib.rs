use protocol::{Enum, Parcel, Protocol, Settings};

#[derive(Protocol)]
pub struct Packet {
    pub payload: String,
    pub id: u32,
}

#[derive(Protocol)]
#[protocol(discriminant = "string")]
pub enum Message {
    #[protocol(discriminator("ack"))]
    Accepted(u16),
    Rejected {
        reason: String,
    },
    Unknown,
}

#[derive(Protocol)]
#[protocol(discriminant = "integer")]
#[repr(u8)]
pub enum Status {
    New = 4,
    #[protocol(discriminator(10))]
    Old,
    Gone,
}

pub fn check(packet: &Packet, message: &Message, status: &Status) {
    let _: protocol::Result<Vec<u8>> = packet.raw_bytes(&Settings::default());
    let _: String = message.discriminator();
    let _: u8 = status.discriminator();
}
