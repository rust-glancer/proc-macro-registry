use simi::prelude::*;
use wasm_bindgen::prelude::*;

#[simi_app("page-root")]
pub struct App;

impl Application for App {
    type Message = ();
    type Context = ();
    type Parent = ();

    fn init() -> Self {
        Self
    }

    fn update(&mut self, _: (), _: ContextPlus<Self>) -> UpdateView {
        false
    }

    fn render(&self, _: RenderContext<Self>) {}
}

pub fn create() -> AppHandle {
    AppHandle::new()
}
