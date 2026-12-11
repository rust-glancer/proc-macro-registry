use retrying::retry;

#[retry(stop = attempts(3))]
pub fn read(value: u32) -> Result<u32, &'static str> {
    Ok(value)
}

#[retry(stop = (attempts(3) | duration(2.0)), wait = fixed(0.1))]
pub async fn read_async() -> Result<(), &'static str> {
    Ok(())
}
