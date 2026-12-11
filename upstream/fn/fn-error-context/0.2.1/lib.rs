use fn_error_context::context;

#[context("parsing {}", input)]
pub fn parse(input: &str) -> anyhow::Result<u8> {
    Ok(input.parse()?)
}

#[context(move, "borrowing")]
pub fn borrow(value: &mut u8) -> anyhow::Result<&mut u8> {
    Ok(&mut *value)
}

#[context("parsing {input}")]
pub async fn parse_async(input: &str) -> anyhow::Result<u8> {
    Ok(input.parse()?)
}
