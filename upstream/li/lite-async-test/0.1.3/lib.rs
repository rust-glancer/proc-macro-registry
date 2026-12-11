#[lite_async_test::async_test]
pub async fn check() {
    assert_eq!(futures_lite::future::ready(4).await, 4);
}
