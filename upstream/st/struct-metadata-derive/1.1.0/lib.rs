use struct_metadata::{Described, MetadataKind};

#[derive(Default, MetadataKind)]
pub struct Custom;

#[derive(Described)]
#[serde(rename = "Example")]
pub struct Record {
    #[serde(rename = "title", alias = "label", default)]
    pub name: String,
    pub count: u32,
}

#[derive(Described)]
#[serde(rename = "alias")]
pub struct Wrapped(pub String);
