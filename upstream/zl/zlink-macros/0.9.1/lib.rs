#![allow(deprecated)]

use zlink::introspect::{self, CustomType as _, Type as _};

#[derive(Debug, introspect::Type, serde::Serialize)]
pub struct Part {
    pub x: u32,
}

#[derive(Debug, introspect::Type, serde::Serialize)]
pub struct Entry {
    #[zlink(flatten)]
    pub part: Part,
    #[zlink(rename = "displayName")]
    pub name: String,
}

#[derive(Debug, introspect::CustomType, serde::Deserialize, serde::Serialize)]
#[zlink(rename = "ResultStatus")]
pub enum Status {
    Ready,
    #[zlink(rename = "failed")]
    Failed,
}

#[derive(Debug, zlink::ReplyError, introspect::ReplyError)]
#[zlink(interface = "org.example.Registry")]
pub enum Failure {
    #[zlink(rename = "MissingEntry")]
    NotFound,
}

#[zlink::proxy("org.example.Registry")]
pub trait Registry {
    async fn status(&mut self) -> zlink::Result<Result<Status, Failure>>;
}

pub struct Backend;

#[zlink::interface("org.example.Registry", types = [Status])]
impl Backend {
    async fn status(&self) -> Status {
        Status::Ready
    }
}

const MAKER: &str = "Example";

pub struct Legacy;

#[zlink::service(interface = "org.example.Registry", vendor = MAKER)]
impl Legacy {
    async fn entry(&self) -> Entry {
        Entry {
            part: Part { x: 1 },
            name: String::new(),
        }
    }
}

pub fn metadata() -> (
    &'static zlink::idl::Type<'static>,
    &'static zlink::idl::CustomType<'static>,
) {
    (Entry::TYPE, Status::CUSTOM_TYPE)
}

#[derive(zlink::Service)]
#[zlink(vendor = MAKER, product = "Registry")]
pub struct Composite(pub Backend);
