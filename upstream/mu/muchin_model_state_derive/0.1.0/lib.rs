use std::any::Any;

pub trait ModelState {
    fn state<T: 'static + Any>(&self) -> &T;
    fn state_mut<T: 'static + Any>(&mut self) -> &mut T;
}

#[derive(muchin_model_state_derive::ModelState)]
pub struct Screen {
    pub title: String,
    pub pages: usize,
}

#[derive(muchin_model_state_derive::ModelState)]
pub enum State {
    Ready(Screen),
}
