use spongefish::{Codec, Encoding, FromNarg, FromUniform, Unit};

#[derive(Codec)]
pub struct Packet {
    pub head: u8,
    #[spongefish(skip)]
    pub cache: String,
    pub tail: u16,
}

#[derive(Encoding, FromUniform, FromNarg)]
pub struct Plain {
    pub payload: u8,
}

#[derive(Clone, Unit)]
pub struct Color {
    pub red: u8,
    pub green: u8,
}
