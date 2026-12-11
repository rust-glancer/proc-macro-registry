#[derive(zurf_enum_derive::TryFromU8)]
#[repr(u8)]
pub enum Channel {
    Primary = 1,
    Backup = 0x23,
}

pub fn round_trip(value: u8) -> Result<u8, u8> {
    Channel::try_from(value).map(u8::from)
}
