use std::str::FromStr;

use sepserde::{DefaultYaSerde, HexBinaryYaSerde, PrimitiveYaSerde, YaDeserialize, YaSerialize};

#[derive(YaSerialize, YaDeserialize)]
pub struct Record {
    pub number: u16,
}

#[derive(PrimitiveYaSerde)]
pub struct Count(pub u16);

#[derive(HexBinaryYaSerde)]
pub struct Flags(pub u8);

impl Flags {
    fn bits(&self) -> u8 {
        self.0
    }
    fn from_bits(bits: u8) -> Option<Self> {
        Some(Self(bits))
    }
}

#[derive(DefaultYaSerde)]
pub struct Label(pub String);

impl std::fmt::Display for Label {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

impl FromStr for Label {
    type Err = ::core::convert::Infallible;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Self(text.into()))
    }
}

pub fn check(record: &Record, label: &Label) -> Result<(String, String), String> {
    Ok((
        sepserde::ser::to_string(record)?,
        sepserde::ser::to_string(label)?,
    ))
}
