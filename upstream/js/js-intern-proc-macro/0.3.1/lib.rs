pub fn literal() -> &'static wasm_bindgen::JsValue {
    js_intern::try_js_intern!("label")
}

pub fn runtime(value: u64) -> u64 {
    js_intern::try_js_intern!(value + 1)
}
