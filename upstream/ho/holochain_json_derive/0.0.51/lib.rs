use holochain_json_derive::DefaultJson;
use serde::{Deserialize, Serialize};

// The published JSON API pins yanked futures 0.3.5. The derive itself
// uses these types by name, so this witness supplies its required interface.
pub struct JsonString(String);

impl JsonString {
    fn from_json(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<&JsonString> for String {
    fn from(value: &JsonString) -> Self {
        value.0.clone()
    }
}

#[derive(Debug)]
pub enum JsonError {
    SerializationError(String),
}

#[derive(Debug, Deserialize, Serialize, DefaultJson)]
pub enum Message {
    Close,
    Text(String),
}

pub fn conversions(message: Message) -> Result<Message, JsonError> {
    let borrowed: JsonString = (&message).into();
    let _: Message = (&borrowed).try_into()?;
    let owned: JsonString = message.into();
    owned.try_into()
}
