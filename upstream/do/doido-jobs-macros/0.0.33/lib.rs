use doido_jobs::{JobContext, JobId, JobQueue, job};

#[job(queue = "io", max_retries = 5)]
async fn deliver(_text: String) -> doido_core::Result<()> {
    Ok(())
}

#[job]
async fn rebuild(_context: &JobContext, _request: String) -> doido_core::Result<()> {
    Ok(())
}

#[job]
async fn compact() -> doido_core::Result<()> {
    Ok(())
}

pub async fn witness(queue: &dyn JobQueue) -> doido_core::Result<(JobId, Vec<JobId>, JobId)> {
    Ok((
        deliver_enqueue(queue, "message".to_owned()).await?,
        rebuild_enqueue_many(queue, ["request".to_owned()]).await?,
        compact_enqueue(queue, serde_json::Value::Null).await?,
    ))
}
