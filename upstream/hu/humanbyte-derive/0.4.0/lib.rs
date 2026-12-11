use humanbyte::{HumanByte, HumanByteSchema, HumanByteSerde};

#[derive(
    HumanByteSerde, HumanByteSchema, humanbyte::HumanByteFromStr, humanbyte::HumanByteDisplay,
)]
pub struct ConfigSize(u64);

#[derive(HumanByte)]
pub struct Size(u64);

pub fn total() -> u64 {
    (Size::kib(2) + Size::b(100)).as_u64()
}

pub fn parse(value: &str) -> Result<ConfigSize, humanbyte::ParseError> {
    value.parse()
}
