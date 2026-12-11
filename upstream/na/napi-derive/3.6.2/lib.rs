use napi::{CallContext, Env, Result, sys};
use napi_derive::{contextless_function, js_function, module_exports, napi};

#[napi(
    js_name = "formatNumber",
    namespace = "tools",
    ts_return_type = "string"
)]
pub fn format_number(value: u32) -> String {
    value.to_string()
}

#[napi(object, object_from_js = false, object_to_js)]
pub struct Options {
    pub count: u32,
}

#[js_function(1)]
pub fn callback(_ctx: CallContext<'_>) -> Result<u32> {
    Ok(1)
}

#[contextless_function]
pub fn simple_callback(_env: Env) -> Result<Option<u32>> {
    Ok(None)
}

#[allow(deprecated)]
#[module_exports]
fn init(_exports: napi::JsObject, _env: Env) -> Result<()> {
    Ok(())
}

pub fn callback_signatures() {
    let _: extern "C" fn(sys::napi_env, sys::napi_callback_info) -> sys::napi_value = callback;
    let _: extern "C" fn(sys::napi_env, sys::napi_callback_info) -> sys::napi_value =
        simple_callback;
    let _: fn(u32) -> String = format_number;
    #[allow(deprecated)]
    let _: fn(napi::JsObject, Env) -> Result<()> = init;
}
