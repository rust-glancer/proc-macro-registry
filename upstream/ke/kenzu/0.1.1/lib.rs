#[derive(kenzu::Builder)]
pub struct Request {
    #[opt(name = RetryCount)]
    retries: u32,
}

pub fn with_retries(count: u32) -> Request {
    Request::new().retries(RetryCount::new(count).expect("count is unrestricted"))
}
