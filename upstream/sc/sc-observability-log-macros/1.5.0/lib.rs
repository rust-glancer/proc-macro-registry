use sc_observability_log::{Level, debug, error, event, info, instrument, trace, warn};

pub fn events(code: u32) {
    trace!("sampling");
    debug!(code = ?code, "sample");
    info!(name: "sync", target: "app", code = %code, "status");
    warn!("delayed");
    error!("failed");
    event!(Level::WARN, code = code, "sample");
}

#[instrument]
pub fn check() -> usize {
    1
}

#[instrument(skip_all)]
pub async fn run(input: String) -> usize {
    input.len()
}
