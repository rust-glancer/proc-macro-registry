#[enum_unwrapper::unique_try_froms]
pub enum Number {
    Small(u8),
    Large(u16),
    Pair([u32; 2]),
}

pub fn unwrap_small(value: Number) -> Result<u8, &'static str> {
    u8::try_from(value)
}
