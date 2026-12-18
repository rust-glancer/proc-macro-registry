use sqlxmq::{CurrentJob, NamedJob};
use sqlxmq_macros::job;

#[job(ordered, retries = 2, name = "flush-now", backoff_secs = 1.5)]
pub async fn flush(_job: CurrentJob, _cache: String) -> Result<(), std::io::Error> {
    Ok(())
}

pub fn named_job() -> &'static NamedJob {
    flush
}
