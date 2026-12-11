use wasm_bindgen::{prelude::*, JsCast as _};
use wasm_refgen::wasm_refgen;

#[derive(Clone)]
#[wasm_bindgen(js_name = Service)]
pub struct RustService;

#[wasm_refgen(js_ref = ServiceRef)]
#[wasm_bindgen(js_class = "Service")]
impl RustService {
    pub fn health(&self) -> bool {
        true
    }
}

pub fn witness(reference: &ServiceRef) -> RustService {
    RustService::from(reference)
}
