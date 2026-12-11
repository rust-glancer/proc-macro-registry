use napi_derive_ohos::{contextless_function, js_function, napi};
use napi_ohos::bindgen_prelude::{FromNapiValue, ToNapiValue, TypeName, ValidateNapiValue};
use napi_ohos::{sys, CallContext, Env, Result};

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

pub fn callback_signatures() {
    let _: extern "C" fn(sys::napi_env, sys::napi_callback_info) -> sys::napi_value = callback;
    let _: extern "C" fn(sys::napi_env, sys::napi_callback_info) -> sys::napi_value =
        simple_callback;
    let _: fn(u32) -> String = format_number;
}

#[napi_derive_ohos::module_exports]
fn customize(_exports: napi_ohos::JsObject) -> Result<()> {
    Ok(())
}

#[napi_derive_ohos::module_init]
fn initialize() {}

#[napi(object, object_to_js = false)]
pub struct Input {
    pub enabled: bool,
}

fn output_object<T: TypeName + ToNapiValue>() {}
fn input_object<T: FromNapiValue + ValidateNapiValue>() {}

const _: fn() = output_object::<Options>;
const _: fn() = input_object::<Input>;
