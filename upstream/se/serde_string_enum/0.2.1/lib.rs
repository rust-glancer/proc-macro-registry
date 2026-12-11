use core::fmt;
use core::str::FromStr;
use serde_string_enum::{
    DeserializeLabeledStringEnum, DeserializeStringEnum, SerializeLabeledStringEnum,
    SerializeStringEnum,
};

#[derive(SerializeLabeledStringEnum, DeserializeLabeledStringEnum)]
pub enum Mode {
    #[string = "read"]
    #[alias = "view"]
    Read,
    #[string = "write"]
    Write,
}

#[derive(SerializeStringEnum, DeserializeStringEnum)]
pub enum Status {
    Ready,
}

impl fmt::Display for Status {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ready")
    }
}

impl FromStr for Status {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "ready" => Ok(Self::Ready),
            _ => Err("unknown status"),
        }
    }
}
