use wasm_bindgen_utils::prelude::*;

#[wasm_export(js_name = "sampleValue")]
pub fn sample(n: u32) -> Result<u32, WasmEncodedError> {
    Ok(n + 1)
}

#[wasm_bindgen]
pub struct Meter {
    offset: u32,
}

#[wasm_export]
impl Meter {
    pub fn read(&self, base: u32) -> Result<u32, WasmEncodedError> {
        Ok(base + self.offset)
    }
}

pub fn witness() -> (WasmEncodedResult<u32>, WasmEncodedResult<u32>) {
    let meter = Meter { offset: 1 };
    (sample__wasm_export(2), meter.read__wasm_export(3))
}
