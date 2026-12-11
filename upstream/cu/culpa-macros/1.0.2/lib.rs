use culpa::{throws as fallible, try_fn as try_body};

type Error = std::num::ParseIntError;

#[fallible]
pub fn parse_count(input: &str) -> u32 {
    input.parse::<u32>()?
}

#[fallible(as Option)]
pub fn first<T: Copy>(slice: &[T]) -> T {
    *slice.first()?
}

#[try_body]
pub fn increment(value: Option<u32>) -> Option<u32> {
    value? + 1
}

#[test]
fn fallible_signatures_keep_success_and_failure_paths() {
    assert!(matches!(parse_count("7"), Ok(7)));
    assert!(parse_count("invalid").is_err());
    assert_eq!(first(&[4u8]), Some(4));
    assert_eq!(first::<u8>(&[]), None);
    assert_eq!(increment(Some(3)), Some(4));
    assert_eq!(increment(None), None);
}

#[fallible(std::io::Error)]
pub async fn async_count() -> u32 {
    std::future::ready(3).await
}

pub async fn await_count() -> Result<u32, std::io::Error> {
    async_count().await
}
