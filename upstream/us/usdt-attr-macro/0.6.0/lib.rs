#[derive(serde::Serialize)]
pub struct Snapshot {
    pub status: u32,
}

#[usdt::provider(provider = "runtime")]
mod tracing_probes {
    use crate::Snapshot;
    pub fn complete(sequence: u64, snapshot: &Snapshot) {}
    pub fn idle() {}
}

pub fn probe(sequence: u64, snapshot: &Snapshot) {
    tracing_probes::complete!(|| (sequence, snapshot));
    tracing_probes::idle!();
}
