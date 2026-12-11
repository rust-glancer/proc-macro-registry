use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(inline_js = "export function answer() { return 42; }")]
extern "C" {
    pub fn answer() -> u32;
}

pub fn cookie() -> std::string::String {
    wasm_bindgen::link_to!(inline_js = "export const cookie = 0;")
}
