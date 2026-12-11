use rahti::{job, jobs::JobError};

#[job(attempts = 5)]
pub async fn notify(id: i64) -> Result<(), JobError> {
    let _ = id;
    Ok(())
}

pub fn job_name() -> &'static str {
    notify::NAME
}
