use safina_async_test::async_test;

#[async_test]
#[allow(unused)]
pub async fn test_async_work() {
    assert_eq!(std::future::ready(2).await, 2);
}
