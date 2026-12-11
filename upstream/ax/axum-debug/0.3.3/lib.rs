#![allow(deprecated)]

use axum::{body::Body, extract::Path};
use axum_debug::debug_handler;

#[debug_handler(body = Body)]
pub async fn lookup(Path(id): Path<u32>) -> String {
    format!("record {id}")
}
