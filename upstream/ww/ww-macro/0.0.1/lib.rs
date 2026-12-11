use std::marker::PhantomData;
use wasm_bindgen::{prelude::wasm_bindgen, JsValue};

struct WrappedWorker<Input, Output>(PhantomData<(Input, Output)>);

impl<Input, Output> WrappedWorker<Input, Output> {
    async fn new(_script: &str) -> Self {
        Self(PhantomData)
    }

    fn run_task(&self, _name: &str, _input: Input, _callback: impl Fn(Output)) {}
}

#[ww_macro::worked("worker.js")]
pub fn compute(input: u32) -> u64 {
    u64::from(input) + 1
}
