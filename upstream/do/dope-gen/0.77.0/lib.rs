use dope::WorkGraph;
use dope_fiber::{fiber, fiber_fn};

#[derive(Clone, Copy, WorkGraph)]
pub enum Work {
    Parse,
    Finish,
}

#[fiber_fn('d)]
pub async fn calculate<'d>(value: u32) -> u64 {
    u64::from(value)
}

pub fn block<'d>(value: u32) -> impl dope::core::executor::task::Fiber<'d, Output = u32> {
    fiber!('d => async move { value + 1 })
}
