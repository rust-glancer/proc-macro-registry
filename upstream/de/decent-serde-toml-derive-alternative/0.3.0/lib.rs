use decent_serde_toml_derive_alternative::{FromToml, ToToml};
use decent_toml_rs_alternative::{FromToml, ToToml};

#[derive(FromToml, ToToml)]
pub struct Record {
    label: String,
    active: bool,
}

#[derive(FromToml, ToToml)]
pub enum Message {
    Empty,
    Named { label: String },
}

pub fn verify(message: &Message) -> Option<Message> {
    let value = message.to_toml()?;
    Message::from_toml(Some(&value))
}
