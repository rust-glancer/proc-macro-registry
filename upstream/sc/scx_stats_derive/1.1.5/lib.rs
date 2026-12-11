use scx_stats::Meta;
use scx_stats_derive::{Stats, stat_doc};

#[stat_doc]
#[derive(Stats)]
#[stat(top)]
pub struct Scheduler {
    #[stat(desc = "Tasks queued")]
    pub queued: u64,
}

pub fn description() -> scx_stats::StatsMeta {
    Scheduler::meta()
}
