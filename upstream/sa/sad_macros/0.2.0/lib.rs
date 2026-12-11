use said::derivation::HashFunctionCode;
use said::sad::{DerivationCode, SerializationFormats, SAD};
use said::SelfAddressingIdentifier;
use serde::Serialize;

#[derive(SAD, Serialize)]
pub struct Event {
    #[said]
    pub identifier: Option<SelfAddressingIdentifier>,
    pub count: u32,
}
