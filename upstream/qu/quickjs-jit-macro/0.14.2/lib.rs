#![allow(dead_code)]

use rquickjs::{FromJs, IntoJs, JsLifetime, Trace};

#[derive(FromJs, IntoJs)]
#[qjs(rename_all = "camelCase")]
struct Settings {
    current_count: u32,
    #[qjs(rename = "label")]
    title: String,
}

#[derive(JsLifetime, Trace)]
struct Retained<'js>(rquickjs::Value<'js>);

#[derive(Clone, JsLifetime, Trace)]
#[rquickjs::class(frozen)]
struct Counter(#[qjs(skip_trace)] u32);

#[rquickjs::methods(rename_all = "camelCase")]
impl Counter {
    pub fn current_value(&self) -> u32 {
        self.0
    }
}

#[rquickjs_macro::function(rename = "increment")]
fn step(value: u32) -> u32 {
    value.wrapping_add(1)
}

#[rquickjs::module(rename = "calculator")]
mod calculator {
    pub fn add(left: u32, right: u32) -> u32 {
        left.wrapping_add(right)
    }
}

fn generated_bindings() {
    fn both<T: for<'js> FromJs<'js> + for<'js> IntoJs<'js>>() {}
    both::<Settings>();

    let _: js_step = js_step;
    let _ = js_calculator;
    let _: rquickjs::loader::Bundle = rquickjs::embed!("arithmetic": "arithmetic.js");
}

#[derive(JsLifetime, Trace)]
#[rquickjs::class(exotic)]
struct Property(u32);

#[rquickjs::exotic]
impl Property {
    #[qjs(get)]
    pub fn value(&self, atom: rquickjs::Atom<'_>) -> Option<u32> {
        (atom.to_string().ok()?.as_str() == "value").then_some(self.0)
    }
}

fn property_value(object: &Property, key: rquickjs::Atom<'_>) -> Option<u32> {
    object.value(key)
}
