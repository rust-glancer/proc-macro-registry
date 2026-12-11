use mirui::{component, timer, trace_fn, trace_span, view};

#[component]
pub struct Marker;

#[view(component = Marker)]
pub fn display() {}

#[timer(every = 1_000)]
pub fn pulse() {}

#[trace_fn("render")]
pub fn render() -> u32 {
    trace_span!("draw", { 42 })
}
