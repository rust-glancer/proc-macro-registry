use commonware_macros::{
    boxed, select, select_loop, stability, stability_scope, test_async, test_collect_traces,
    test_traced,
};
use commonware_runtime::telemetry::traces::collector::TraceStorage;
use std::future::{Ready, ready};

#[stability(BETA)]
pub fn protocol() {}

stability_scope!(DELTA, cfg(unix) { pub struct HostUnix; });

#[boxed]
pub async fn typed(value: usize) -> usize {
    value + 1
}

#[test_async]
async fn asynchronous_test() {
    assert_eq!(typed(0).await, 1);
}

#[test_traced("info")]
fn traced_test() {
    tracing::info!("fixture");
}

#[test_collect_traces]
fn collected_test(_storage: TraceStorage) {
    tracing::debug!("fixture");
}

pub async fn pick() -> usize {
    select! { n = ready(1) => n }
}

pub struct Stop;

impl Stop {
    pub fn stopped(&self) -> Ready<()> {
        ready(())
    }
}

pub async fn run(context: Stop) {
    select_loop! {
        context,
        on_stopped => {},
        _ = ready(()) => {},
    }
}
