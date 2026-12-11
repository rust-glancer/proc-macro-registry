#[quickcheck_async::tokio]
async fn stable_length(value: String) -> bool {
    value.len() == value.clone().len()
}

#[quickcheck_async::async_std]
async fn stable_count(value: u32) -> bool {
    value.to_string().parse::<u32>() == Ok(value)
}
