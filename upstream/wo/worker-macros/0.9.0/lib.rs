use worker::{DurableObject, Env, Request, Response, Result, State, durable_object, send};

#[durable_object(fetch)]
pub struct Counter {
    _state: State,
}

impl DurableObject for Counter {
    fn new(state: State, _env: Env) -> Self {
        Self { _state: state }
    }

    async fn fetch(&self, _request: Request) -> Result<Response> {
        Response::ok("count")
    }
}

pub async fn fetch_wrapper(
    counter: &Counter,
    request: worker::worker_sys::web_sys::Request,
) -> std::result::Result<worker::wasm_bindgen::JsValue, worker::wasm_bindgen::JsValue> {
    counter.fetch(request).await
}

#[send]
pub async fn sendable() -> u32 {
    let value = std::rc::Rc::new(7);
    std::future::ready(()).await;
    *value
}

pub fn checked_future() -> impl std::future::Future<Output = u32> + Send {
    sendable()
}

#[worker::event(fetch)]
pub async fn handle(_request: Request, _env: Env, _ctx: worker::Context) -> Result<Response> {
    Response::ok("ready")
}
