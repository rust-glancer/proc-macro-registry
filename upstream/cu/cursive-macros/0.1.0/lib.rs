use std::sync::Arc;

use cursive_core::{utils::markup::StyledString, views::TextView};

#[cursive_core::blueprint(TextView::empty(), name = "Preview")]
struct Blueprint {
    content: StyledString,
}

pub struct Callback(Arc<dyn Fn(u32) + Send + Sync>);

impl Callback {
    #[cursive_macros::callback_helpers]
    pub fn new<F: Fn(u32) + Send + Sync + 'static>(callback: F) -> Self {
        Self(Arc::new(callback))
    }
}

pub fn wrap() -> Callback {
    let callback = Callback::new_cb(|_| {});
    Callback::new_with_cb(callback)
}

pub fn call(callback: Callback, value: u32) {
    (callback.0)(value);
}

pub struct MutableCallback(Box<dyn FnMut(u32)>);

impl MutableCallback {
    #[cursive_macros::callback_helpers]
    pub fn new<F: FnMut(u32) + 'static + Send + Sync>(callback: F) -> Self {
        Self(Box::new(callback))
    }
}

pub fn call_mutable(value: u32) {
    let callback = MutableCallback::new_cb(|_| {});
    let mut wrapped = MutableCallback::new_with_cb(callback);
    (wrapped.0)(value);
}
