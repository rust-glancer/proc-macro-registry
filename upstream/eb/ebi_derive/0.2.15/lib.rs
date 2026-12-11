use anyhow::{Result, anyhow};
use ebi_activity_key::{ActivityKey, HasActivityKey, TranslateActivityKey};

pub enum EbiInput {
    String(String, ()),
    Other,
}

impl EbiInput {
    fn get_type(&self) -> InputType {
        InputType
    }
}

struct InputType;

impl InputType {
    fn get_article(&self) -> &'static str {
        "an"
    }
}

impl std::fmt::Display for InputType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("input")
    }
}

pub trait FromEbiTraitObject: Sized {
    fn from_trait_object(object: EbiInput) -> Result<Box<Self>>;
}

#[derive(ebi_derive::EbiInputEnum)]
pub enum Mode {
    #[strum(serialize = "alternate")]
    Plain,
    Detailed,
}

#[derive(ebi_derive::ActivityKey)]
pub struct Log {
    pub activity_key: ActivityKey,
}

impl TranslateActivityKey for Log {
    fn translate_using_activity_key(&mut self, to_activity_key: &mut ActivityKey) {
        self.activity_key = to_activity_key.clone();
    }
}

pub mod attribute_key {
    pub struct AttributeKey;

    pub mod has_attribute_key {
        use super::AttributeKey;

        pub trait HasAttributeKey {
            fn attribute_key(&self) -> &AttributeKey;
            fn attribute_key_mut(&mut self) -> &mut AttributeKey;
        }
    }

    #[derive(ebi_derive::AttributeKey)]
    pub struct Record {
        pub attribute_key: AttributeKey,
    }
}

pub fn key(log: &Log) -> &ActivityKey {
    log.activity_key()
}

pub fn parse(value: EbiInput) -> Result<Box<Mode>> {
    Mode::from_trait_object(value)
}

pub const DETAILED: &str = Mode::Detailed.into_str();
