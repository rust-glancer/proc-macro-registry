use nestle::core::error::{DecodeError, EncodeError};
use nestle::core::Nestle;

#[derive(nestle::derives::Nestle)]
#[nestle(width = 32)]
pub struct Key {
    pub group: u16,
    pub slot: u16,
}

pub fn round_trip(key: Key) -> Result<Result<Key, DecodeError>, EncodeError> {
    Ok(Key::decode(key.encode()?))
}

#[derive(nestle::derives::Nestle)]
#[nestle(width = 24)]
pub struct Pair(pub u8, pub u16);
