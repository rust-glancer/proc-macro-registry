use build_async::{_async, _await_async, _await_sync};

#[_async]
pub fn calculate(value: u32) -> u32 {
    value * 2
}

#[_async]
pub fn evaluate(value: u32) -> u32 {
    _await!(calculate(value))
}

pub async fn consume(value: u32) -> u32 {
    evaluate_async(value).await
}
