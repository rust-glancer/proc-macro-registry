#![allow(dead_code)]

use rquickjs::class::Trace;
use rquickjs::{FromJs, IntoJs, JsLifetime};

#[derive(FromJs, IntoJs)]
#[qjs(rename_all = "camelCase")]
struct Settings {
    current_count: u32,
    #[qjs(rename = "label")]
    title: String,
}

#[derive(JsLifetime, Trace)]
struct Retained<'js> {
    value: rquickjs::Value<'js>,
    #[qjs(skip_trace)]
    count: u64,
}

#[derive(Clone, JsLifetime, Trace)]
#[rquickjs::class(frozen)]
struct Counter {
    #[qjs(skip_trace)]
    value: u32,
}

#[rquickjs::methods(rename_all = "camelCase")]
impl Counter {
    pub fn current_value(&self) -> u32 {
        self.value
    }
}

#[rquickjs_macro::function(rename = "increment")]
fn step(value: u32) -> u32 {
    value.wrapping_add(1)
}

#[rquickjs::module(rename = "calculator")]
mod calculator {
    #[rquickjs::function]
    pub fn add(left: u32, right: u32) -> u32 {
        left.wrapping_add(right)
    }
}

fn generated_bindings() {
    fn both<T: for<'js> FromJs<'js> + for<'js> IntoJs<'js>>() {}
    both::<Settings>();

    fn callback<'js, F: rquickjs::function::IntoJsFunc<'js, (u32,)>>(_: F) {}
    callback(js_step);
    let _ = js_calculator;
    let _: rquickjs::loader::Bundle = rquickjs::embed!("arithmetic": "arithmetic.js");
}

#[rquickjs::function(prefix = "native_", rename = "sum")]
pub fn combine(left: u32, middle: u32, right: u32) -> u32 {
    left + middle + right
}

#[rquickjs::module(prefix = "native_", rename = "math")]
pub mod arithmetic {
    #[rquickjs::function]
    pub fn increment(value: u32) -> u32 {
        value + 1
    }
}

#[derive(Clone, Trace, JsLifetime)]
#[rquickjs::class(exotic)]
pub struct Properties {
    value: u32,
}

#[rquickjs::exotic]
impl Properties {
    #[qjs(get)]
    pub fn lookup(&self, key: rquickjs::Atom<'_>) -> Option<u32> {
        (key.to_string().ok()? == "value").then_some(self.value)
    }
}

fn callbacks() {
    fn callback<'js, F: rquickjs::function::IntoJsFunc<'js, (u32, u32, u32)>>(_: F) {}
    fn module<M: rquickjs::module::ModuleDef>(_: M) {}
    callback(native_combine);
    module(native_arithmetic);
}
