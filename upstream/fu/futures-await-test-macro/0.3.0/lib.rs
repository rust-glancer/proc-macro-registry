#[cfg(test)]
#[futures_await_test::async_test]
async fn increments() {
    let value = async { 1 }.await;
    assert_eq!(value + 1, 2);
}

#[cfg(test)]
#[futures_await_test::async_test]
#[ignore]
pub async fn fallible() -> Result<(), std::io::Error> {
    async { Ok(()) }.await
}
