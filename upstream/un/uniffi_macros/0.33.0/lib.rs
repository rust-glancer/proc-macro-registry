use std::{fmt, sync::Arc};

uniffi::setup_scaffolding!("witness");

#[derive(uniffi::Record)]
pub struct Message {
    pub contents: String,
}

#[derive(uniffi::Enum)]
pub enum Color {
    Red,
    Blue,
}

#[derive(Debug, uniffi::Error)]
pub enum Failure {
    Invalid,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid")
    }
}

impl std::error::Error for Failure {}

#[derive(uniffi::Object)]
pub struct Engine {
    value: u32,
}

#[uniffi::export]
impl Engine {
    #[uniffi::constructor(default(value = 42))]
    pub fn new(value: u32) -> Arc<Self> {
        Arc::new(Self { value })
    }

    #[uniffi::method(name = "readValue")]
    pub fn read_value(&self) -> u32 {
        self.value
    }
}

#[uniffi::export(name = "sayHello", default(name = "friend"))]
pub fn greet(name: String) -> String {
    name
}

pub struct UserId(pub u64);
uniffi::custom_newtype!(UserId, u64);

pub struct Count(pub u64);
uniffi::custom_type!(Count, u64, {
    lower: |count| count.0,
    try_lift: |value| Ok(Count(value)),
});

#[uniffi_macros::trait_interface]
pub trait Viewer {
    fn render(&self);
}

pub fn component_tag() -> UniFfiTag {
    UniFfiTag
}

mod converters {
    pub struct UniFfiTag;
}

pub struct ExternalId(u32);

unsafe impl uniffi::FfiConverter<converters::UniFfiTag> for ExternalId {
    type FfiType = u32;

    fn lower(value: ExternalId) -> Self::FfiType {
        value.0
    }

    fn try_lift(value: Self::FfiType) -> uniffi::Result<Self> {
        Ok(Self(value))
    }

    fn write(value: Self, buf: &mut Vec<u8>) {
        <u32 as uniffi::FfiConverter<converters::UniFfiTag>>::write(value.0, buf);
    }

    fn try_read(buf: &mut &[u8]) -> uniffi::Result<Self> {
        <u32 as uniffi::FfiConverter<converters::UniFfiTag>>::try_read(buf).map(Self)
    }

    const TYPE_ID_META: uniffi::MetadataBuffer =
        <u32 as uniffi::FfiConverter<converters::UniFfiTag>>::TYPE_ID_META;
}

uniffi::use_remote_type!(converters::ExternalId);

pub fn lower_remote(value: ExternalId) -> u32 {
    <ExternalId as uniffi::FfiConverter<UniFfiTag>>::lower(value)
}
