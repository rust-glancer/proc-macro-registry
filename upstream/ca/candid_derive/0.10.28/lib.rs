use candid::{CandidType as WireType, candid_method, export_service};
use serde::Deserialize;

#[derive(WireType, Deserialize)]
pub struct Request {
    #[serde(rename = "key")]
    pub id: u64,
    #[serde(with = "serde_bytes")]
    pub bytes: Vec<u8>,
}

#[derive(WireType)]
#[candid_path("candid")]
pub struct CustomPath {
    pub id: u64,
}

#[candid_method(query, rename = "getRecord")]
pub fn fetch(id: u64) -> Request {
    Request { id, bytes: vec![] }
}

export_service!();

pub fn service() -> String {
    __export_service()
}

#[derive(candid::CandidType)]
pub struct Envelope<T: Clone> {
    pub value: T,
}

pub fn uses_generic_candid_type(value: Envelope<u32>) -> Vec<u8> {
    candid::encode_one(value).unwrap()
}

#[derive(WireType)]
pub enum Reply<'a, T: Clone, S = String>
where
    S: Send,
{
    Ok(&'a T),
    Error(S),
}

pub fn encode_reply(value: Reply<'_, u32>) -> Vec<u8> {
    candid::encode_one(value).unwrap()
}
