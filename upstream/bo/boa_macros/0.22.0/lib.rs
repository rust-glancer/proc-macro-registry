use boa_engine::prelude::{Finalize, JsData, Trace, js_str};
use boa_engine::value::{TryFromJs, TryIntoJs, js_object, js_value};
use boa_engine::{Context, JsObject, JsResult, JsValue, Module, boa_class, boa_module};

#[derive(TryFromJs, TryIntoJs)]
pub struct Point {
    #[boa(rename = "xValue", from_js_with = "identity")]
    pub x: i32,
}

fn identity(value: &i32, _: &mut Context) -> JsResult<i32> {
    Ok(*value)
}

pub const JS: boa_engine::string::JsStr<'static> = js_str!("abc");
pub const UTF16: &[u16] = boa_macros::utf16!("abc");

pub fn object(context: &mut Context, n: i32) -> JsObject {
    js_object!({ value: n }, context)
}

pub fn array(context: &mut Context, n: i32) -> JsValue {
    js_value!([n, 2], context)
}

#[derive(Default, Finalize, JsData, Trace)]
pub struct Wrapper;

#[derive(Clone, Copy, Finalize, Trace)]
#[boa_gc(empty_trace)]
pub struct EmptyTrace;

fn native_data<T: boa_engine::JsData + boa_gc::Trace + boa_gc::Finalize>() {}

const _: fn() = native_data::<Wrapper>;

#[boa_class]
impl Wrapper {}

#[boa_module]
mod builtin {
    pub const VALUE: i32 = 42;
}

pub fn module(context: &mut Context) -> Module {
    builtin::boa_module(None, context)
}
