#[derive(Debug)]
pub struct StoreError;

fn should_retry(_: &StoreError) -> bool {
    true
}

#[backon_macros::backon(when = should_retry)]
pub fn load() -> Result<u32, StoreError> {
    Ok(1)
}

#[backon_macros::backon]
pub async fn read() -> Result<u32, StoreError> {
    Ok(1)
}

#[backon_macros::backon(context = true)]
pub async fn read_count(key: String, offset: usize) -> Result<usize, StoreError> {
    Ok(key.len() + offset)
}
