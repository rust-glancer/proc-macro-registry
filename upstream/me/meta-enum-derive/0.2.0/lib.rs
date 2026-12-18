use meta_enum::{MetaEnum, ParseMetaEnumError};

#[derive(meta_enum_derive::MetaEnum)]
pub enum Priority {
    Urgent = 3,
    Standard,
}
