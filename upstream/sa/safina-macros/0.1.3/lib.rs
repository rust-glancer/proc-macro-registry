use std::time::Duration;

#[safina::async_test(timeout_sec = 3)]
async fn check_timer() {
    std::future::ready(()).await;
}
