#[facet_testhelpers::test]
fn sync_check() {}

#[facet_testhelpers::test(tokio::test)]
async fn async_check() {
    std::future::ready(()).await;
}
