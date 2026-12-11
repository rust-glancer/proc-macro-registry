#[facet_testhelpers::test]
fn default_case() -> Result<(), std::io::Error> {
    Ok(())
}

#[facet_testhelpers::test(tokio::test(flavor = "current_thread"))]
async fn async_case() {
    std::future::ready(()).await;
}
