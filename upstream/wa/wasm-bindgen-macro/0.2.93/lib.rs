use wasm_bindgen as bridge;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(module = "/helpers.js")]
unsafe extern "C" {
    #[wasm_bindgen(js_name = plusOne)]
    pub fn plus_one(value: u32) -> u32;
}

#[wasm_bindgen(wasm_bindgen = bridge, js_name = twice, skip_typescript)]
pub fn double(value: u32) -> u32 {
    value * 2
}

pub fn types() -> (String, String, String) {
    let _: fn(u32) -> u32 = plus_one;
    let _: fn(u32) -> u32 = double;
    (
        bridge::link_to!(inline_js = "export default 42;"),
        bridge::link_to!(module = "/helpers.js"),
        bridge::link_to!(raw_module = "./helpers.js"),
    )
}

#[wasm_bindgen(module = "/helpers.js")]
unsafe extern "C" {
    #[wasm_bindgen(js_name = Buffer,)]
    #[derive(Clone, Debug)]
    pub type JsBuffer;

    #[wasm_bindgen(method)]
    pub fn len(this: &JsBuffer) -> u32;

    #[wasm_bindgen(method, js_name = withValue)]
    pub fn with_value(this: &JsBuffer, value: u32) -> u32;
}

const _: fn(&JsBuffer) -> u32 = JsBuffer::len;
const _: fn(&JsBuffer, u32) -> u32 = JsBuffer::with_value;

#[wasm_bindgen]
#[derive(Clone, Copy)]
pub enum Priority {
    Normal = "normal",
    High = "high",
}

pub fn as_js_value(priority: Priority) -> bridge::JsValue {
    priority.into()
}

#[wasm_bindgen]
/// Expose the JavaScript console.
unsafe extern "C" {
    #[wasm_bindgen(js_namespace = console,)]
    pub fn log(message: &str);
}

#[wasm_bindgen(module = "/helpers.js")]
unsafe extern "C" {
    #[wasm_bindgen(extends = JsBuffer)]
    #[derive(Clone, Debug)]
    pub type Queue;

    #[wasm_bindgen(constructor,)]
    pub fn new(size: u32) -> Queue;

    #[wasm_bindgen(static_method_of = Queue)]
    pub fn empty() -> Queue;

    #[wasm_bindgen(getter, method)]
    pub fn size(this: &Queue) -> u32;

    #[wasm_bindgen(method, setter)]
    pub fn set_size(this: &Queue, size: u32);
}

pub fn queue_size() -> u32 {
    log("measuring queue");
    let queue = Queue::new(1);
    queue.set_size(Queue::empty().size());
    let _: &JsBuffer = &queue;
    queue.size()
}
