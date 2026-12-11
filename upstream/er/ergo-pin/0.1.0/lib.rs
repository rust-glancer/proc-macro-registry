use core::pin::Pin;
use ergo_pin::ergo_pin;

pub struct Value(pub usize);

impl Value {
    pub fn size(self: Pin<&mut Self>) -> usize {
        self.0
    }
}

#[ergo_pin]
pub fn length(value: Value) -> usize {
    pin!(value).size()
}

#[ergo_pin]
pub fn local(value: Value) -> usize {
    let mut local = pin!(value);
    local.as_mut().size()
}
