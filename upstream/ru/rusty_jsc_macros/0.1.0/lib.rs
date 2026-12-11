use rusty_jsc::{callback, JSContext, JSObject, JSValue};

#[callback]
pub fn length(
    context: JSContext,
    _function: JSObject,
    _this: JSObject,
    arguments: &[JSValue],
) -> Result<JSValue, JSValue> {
    Ok(JSValue::number(&context, arguments.len() as f64))
}
