use wasm_dbms_api::prelude::Uint32;
use wasm_dbms_macros::Encode;

#[derive(Encode)]
pub struct Coordinate {
    pub x: Uint32,
    pub y: Uint32,
}
