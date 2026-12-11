use rust_jsc::{JSContext, JSObject, JSResult, JSValue, PrivateData};

#[rust_jsc::callback]
pub fn greet(
    ctx: JSContext,
    _function: JSObject,
    _object: JSObject,
    _args: &[JSValue],
) -> JSResult<JSValue> {
    Ok(JSValue::undefined(&ctx))
}

#[rust_jsc::initialize]
pub fn initialize(_ctx: JSContext, _object: JSObject) {}

#[rust_jsc::finalize]
pub fn finalize(_data: PrivateData) {}
