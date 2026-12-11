use techy::core::TrivialLang;
use techy::error::{DiagnosticInfo, ToDiagnosticValue};
use techy::serialize::{DeserializableValue, SerializableLang, SerializableValue};

#[derive(Debug, Clone, ToDiagnosticValue)]
pub enum Kind {
    EndOfInput,
    BadToken,
}

#[derive(Debug, Clone, DiagnosticInfo)]
#[diagnostic(id = "fixture.parse.failed", message = "could not parse {token}")]
pub struct Condition {
    #[diagnostic(key = "source-token")]
    pub token: String,
    pub kind: Kind,
}

#[derive(Debug, Clone, Copy)]
pub struct FixtureLang;

impl TrivialLang for FixtureLang {}
impl SerializableLang for FixtureLang {}

#[derive(SerializableValue, DeserializableValue)]
#[serial(lang = FixtureLang)]
pub struct Record {
    #[serial(name = "id")]
    pub index: u32,
}

pub fn diagnostic(token: &str) -> String {
    Condition::new(token, Kind::BadToken).to_string()
}

pub fn has_serialization<T: SerializableValue<FixtureLang> + DeserializableValue<FixtureLang>>() {}

pub fn record_serialization() {
    has_serialization::<Record>();
}
