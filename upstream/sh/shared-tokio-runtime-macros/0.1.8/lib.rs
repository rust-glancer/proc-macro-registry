#[shared_tokio_runtime::runtime_test]
async fn uses_runtime() {
    std::future::ready(()).await;
}
