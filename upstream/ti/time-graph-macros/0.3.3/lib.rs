use time_graph::instrument;

#[instrument]
pub fn increment(value: u32) -> u32 {
    value + 1
}

#[instrument(name = "worker")]
pub async fn run(value: u32) -> u32 {
    value
}

#[instrument("reset step")]
pub fn reset() {}
