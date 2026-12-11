use djin_protocol::{Enum, Parcel};
use djin_protocol_derive::Protocol;

#[derive(Protocol)]
pub struct Packet {
    len: u16,
    #[protocol(length_prefix(elements(len)))]
    pub content: String,
}

#[derive(Protocol)]
#[repr(u8)]
#[protocol(discriminant = "integer")]
pub enum Mode {
    Basic = 1,
    Advanced = 9,
}

pub fn packet_name() -> &'static str {
    Packet::TYPE_NAME
}

pub fn mode_id(mode: Mode) -> u8 {
    mode.discriminator()
}
