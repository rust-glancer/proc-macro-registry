#[cfg(test)]
#[async_std_test::async_test]
async fn task_result() -> std::io::Result<()> {
    let value = std::future::ready(42).await;
    assert_eq!(value, 42);
    Ok(())
}
