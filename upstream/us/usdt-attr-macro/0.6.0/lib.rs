#[derive(serde::Serialize)]
pub struct Snapshot {
    pub status: u32,
}

#[usdt::provider(provider = "runtime")]
mod tracing_probes {
    use crate::Snapshot;
    fn complete(sequence: u64, snapshot: &Snapshot) {}
}

pub fn probe(sequence: u64, snapshot: &Snapshot) {
    tracing_probes::complete!(|| (sequence, snapshot));
}
