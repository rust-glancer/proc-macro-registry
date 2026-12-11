use zerogc::{GcSafe, Trace};
use zerogc_derive::Trace;

#[derive(Trace)]
pub struct Value {
    pub value: u32,
}

#[derive(Clone, Copy, Trace)]
#[zerogc(copy, nop_trace)]
pub struct Word(pub u32);

pub fn needs_trace() -> bool {
    Value::NEEDS_TRACE
}
