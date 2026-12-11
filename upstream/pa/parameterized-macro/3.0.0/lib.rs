use parameterized::parameterized;

#[parameterized(value = {1, 2, 3})]
pub fn check(value: u32) {
    assert!(value > 0);
}

#[parameterized(value = {1})]
#[parameterized_macro(tokio::test)]
async fn check_async(value: u32) {
    assert!(std::future::ready(value > 0).await);
}
