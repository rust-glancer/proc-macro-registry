pub use dumpster as gc;
use dumpster::Trace;

#[derive(Trace)]
pub struct Node<T> {
    pub data: T,
}

#[derive(Trace)]
#[dumpster(crate = crate::gc)]
pub enum Choice {
    None,
    Count(u32),
}
