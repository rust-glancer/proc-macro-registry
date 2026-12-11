#[remove_async_await::remove_async_await]
async fn count_task() -> u32 {
    3
}

#[remove_async_await::remove_async_await]
pub async fn count() -> u32 {
    let result = count_task().await;
    result
}

fn checked_task() -> Result<u32, std::io::Error> {
    Ok(count())
}

#[remove_async_await::remove_async_await]
pub async fn checked_count() -> Result<u32, std::io::Error> {
    Ok(checked_task().await?)
}
