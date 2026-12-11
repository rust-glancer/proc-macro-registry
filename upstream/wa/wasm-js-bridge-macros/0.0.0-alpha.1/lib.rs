#[wasm_js_bridge::wasm_export]
pub fn label(text: &str) -> usize {
    text.len()
}

pub fn published() -> fn(&str) -> Result<wasm_bindgen::JsValue, wasm_bindgen::JsError> {
    __wasm_label
}
