use wasm_bindgen::{prelude::wasm_bindgen, JsValue};
use wasm_bindgen_derive::TryFromJsValue;

#[derive(TryFromJsValue)]
#[wasm_bindgen]
#[derive(Clone)]
pub struct Key(u32);

pub fn try_key(value: &JsValue) -> Result<Key, String> {
    Key::try_from(value)
}
