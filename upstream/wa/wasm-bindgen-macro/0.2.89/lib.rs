use wasm_bindgen as bridge;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(module = "/helpers.js")]
unsafe extern "C" {
    #[wasm_bindgen(js_name = plusOne)]
    pub fn plus_one(value: u32) -> u32;
}

#[wasm_bindgen(wasm_bindgen = bridge, js_name = twice, skip_typescript)]
pub fn double(value: u32) -> u32 {
    value * 2
}

pub fn types() {
    let _: fn(u32) -> u32 = plus_one;
    let _: fn(u32) -> u32 = double;
}

#[wasm_bindgen(module = "/helpers.js")]
unsafe extern "C" {
    #[wasm_bindgen(js_name = Buffer)]
    pub type JsBuffer;

    #[wasm_bindgen(method)]
    pub fn len(this: &JsBuffer) -> u32;

    #[wasm_bindgen(method, js_name = withValue)]
    pub fn with_value(this: &JsBuffer, value: u32) -> u32;
}

const _: fn(&JsBuffer) -> u32 = JsBuffer::len;
const _: fn(&JsBuffer, u32) -> u32 = JsBuffer::with_value;
