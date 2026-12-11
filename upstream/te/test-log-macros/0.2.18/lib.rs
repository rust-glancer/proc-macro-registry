#[cfg(test)]
mod tests {
    use test_log::test as logged;

    #[logged(tokio::test(start_paused = true))]
    async fn wrapped_async_test() {
        let instant = tokio::time::Instant::now();
        let duration = std::time::Duration::from_secs(2);
        tokio::time::sleep(duration).await;
        assert_eq!(instant.elapsed(), duration);
    }

    #[logged]
    #[test_log(default_log_filter = "debug")]
    fn local_log_filter() {}

    #[logged]
    #[std::prelude::v1::test]
    fn prelude_test() {}
}
