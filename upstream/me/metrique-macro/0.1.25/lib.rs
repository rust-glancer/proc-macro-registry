use metrique::{CloseValue, metrics};

#[metrics(closeable_entry)]
pub struct Stats {
    pub count: u64,
    #[metrics(ignore)]
    pub extra: String,
}

pub fn close(stats: Stats) -> StatsEntry {
    stats.close()
}
