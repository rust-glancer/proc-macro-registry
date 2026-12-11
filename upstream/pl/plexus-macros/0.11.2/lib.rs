use plexus_auth_core::{
    AttachmentSite, Credential, CredentialFieldMarker, CredentialKind, HeaderName,
};
use plexus_macros::{method, PlexusWire};

#[derive(PlexusWire)]
pub struct Request {
    amount: u32,
}

#[derive(PlexusWire)]
pub enum Reply {
    Ready,
    Failed { details: String },
}

#[method(name = "echo", description = "Echo request")]
pub fn ping(request: Request) -> u32 {
    request.amount
}

#[allow(deprecated)]
#[plexus_macros::hub_method]
pub fn health() -> bool {
    true
}

pub const REQUEST_SCHEMA: fn() -> serde_json::Value = ping_schema;
pub const HEALTH_SCHEMA: fn() -> serde_json::Value = health_schema;

#[derive(plexus_macros::PlexusRequest)]
pub struct Context {
    #[from_header("origin")]
    pub origin: Option<String>,
}

pub const PLUGIN_ID: uuid::Uuid = uuid::Uuid::nil();

#[derive(plexus_macros::HandleEnum)]
#[handle(plugin_id = "crate::PLUGIN_ID", version = "1.0.0")]
pub enum Topic {
    #[handle(method = "status")]
    Status,
}

#[derive(plexus_macros::Credentials)]
pub struct Credentials {
    #[credential(kind = "bearer", attach_as = "header:authorization")]
    pub token: Credential<String>,
}

#[derive(plexus_macros::Deserialize)]
#[serde(tag = "type")]
pub enum Event {
    Ready,
    Reply { message: String },
}

pub fn to_handle(topic: Topic) -> plexus_core::Handle {
    topic.into()
}
