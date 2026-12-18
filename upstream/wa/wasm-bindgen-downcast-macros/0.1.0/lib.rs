use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen_downcast::DowncastJS;

#[wasm_bindgen]
#[derive(DowncastJS)]
pub struct Person {
    _name: String,
}

pub fn token() -> &'static wasm_bindgen_downcast::DowncastToken {
    Person::token()
}
