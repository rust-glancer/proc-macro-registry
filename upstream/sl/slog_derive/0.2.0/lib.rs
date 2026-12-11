use serde::Serialize;
use slog_derive::{SerdeValue, KV};

#[derive(KV)]
pub struct Request {
    pub name: String,
    #[slog(skip)]
    pub id: u64,
}

#[derive(Clone, Serialize, SerdeValue)]
pub struct Response {
    pub status: u16,
}

#[derive(KV)]
pub enum Marker {
    Red,
    Green,
}
