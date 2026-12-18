use kaja_callback_macro::callback;
use wasm_bindgen::prelude::wasm_bindgen;

pub struct InitFn(pub fn());
inventory::collect!(InitFn);

#[callback("notify")]
pub fn notice() {}
