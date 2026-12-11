use derive_jserror::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

#[derive(Debug, thiserror::Error, JsError)]
#[error("request failed")]
pub struct Fault;

#[derive(Debug, thiserror::Error, JsError)]
pub enum Problem {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error("record missing")]
    Missing,
}

#[wasm_bindgen]
pub fn fail() -> Result<(), Fault> {
    Err(Fault)
}

pub fn convert(problem: Problem) -> wasm_bindgen::JsValue {
    problem.into()
}
