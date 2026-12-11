use std::str::FromStr;

#[derive(
    Default, einvoice_deps_yaserde_derive::YaSerialize, einvoice_deps_yaserde_derive::YaDeserialize,
)]
#[yaserde(rename = "invoice")]
pub struct Invoice {
    pub number: String,
}

#[derive(einvoice_deps_yaserde_derive::PrimitiveYaSerde)]
pub struct Number(u32);

#[derive(einvoice_deps_yaserde_derive::DefaultYaSerde)]
pub struct Existing(u32);

impl std::fmt::Display for Existing {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

impl FromStr for Existing {
    type Err = std::num::ParseIntError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self(value.parse()?))
    }
}

#[derive(einvoice_deps_yaserde_derive::HexBinaryYaSerde)]
pub struct Flags(u8);

impl Flags {
    pub fn from_bits(bits: u8) -> Option<Self> {
        Some(Self(bits))
    }
}
