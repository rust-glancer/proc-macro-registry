use ofdbox_yaserde::{DefaultYaSerde, HexBinaryYaSerde, PrimitiveYaSerde};

#[derive(PrimitiveYaSerde)]
pub struct Size(pub u32);

#[derive(HexBinaryYaSerde)]
pub struct Bits(u8);

impl Bits {
    fn from_bits(value: u8) -> Option<Self> {
        (value <= 3).then_some(Self(value))
    }
}

#[derive(DefaultYaSerde)]
pub struct Label(String);

impl std::fmt::Display for Label {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

impl std::str::FromStr for Label {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Self(text.to_owned()))
    }
}

#[derive(Default, ofdbox_yaserde::YaSerialize, ofdbox_yaserde::YaDeserialize)]
pub struct Invoice {
    pub id: u64,
}
