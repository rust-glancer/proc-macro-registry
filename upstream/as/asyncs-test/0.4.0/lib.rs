#[asyncs::test(parallelism = 1)]
async fn check_runtime() -> std::io::Result<()> {
    std::future::ready(Ok(())).await
}
