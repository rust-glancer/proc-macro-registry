#[test_trace::test]
fn sync_test() {
    assert_eq!(2 + 2, 4);
}

#[test_trace::test(tokio::test(flavor = "current_thread"))]
async fn async_test() {
    std::future::ready(()).await;
}
