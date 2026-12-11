use ll::{task, Task};

#[task]
pub async fn build(task: &Task) -> anyhow::Result<()> {
    Ok(())
}

#[task(sync, data(path))]
pub fn check(task: &Task, path: &str) -> anyhow::Result<()> {
    Ok(())
}
