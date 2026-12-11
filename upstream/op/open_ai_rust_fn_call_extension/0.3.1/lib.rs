use open_ai_rust::logoi::input::tool::raw_macro::FunctionCallable;
use open_ai_rust::{FunctionCallRaw, FunctionParamRaw};
use open_ai_rust_fn_call_extension::{function_call, tool, FunctionCall};

#[derive(FunctionCall)]
pub struct Request {
    #[function_call(rename = "phrase", description = "Search terms")]
    pub query: String,
    pub limit: Option<u32>,
    #[function_call(skip)]
    pub note: usize,
}

#[derive(FunctionCall)]
pub enum Mode {
    Fast,
    Complete,
}

#[function_call("Counts rows")]
pub fn count(#[function_call_description = "Count limit"] limit: u16) -> u16 {
    limit
}

#[tool("Adds two values")]
pub async fn total(left: u32, right: u32) -> u32 {
    left + right
}

pub fn schema() -> open_ai_rust::logoi::input::tool::FunctionCall {
    Request::fn_schema()
}

pub const COUNT_SCHEMA: FunctionCallRaw<'static> = COUNT;
