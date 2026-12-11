use rust_observer::tracing::OptionalTraceContext;
use rust_observer_trace_macro::trace;

#[trace]
pub fn read(trace_ctx: OptionalTraceContext, value: u64) -> u64 {
    let _ = trace_ctx;
    value
}

#[trace(Server)]
pub async fn handle(ctx: OptionalTraceContext) -> u64 {
    let _ = ctx;
    1
}
