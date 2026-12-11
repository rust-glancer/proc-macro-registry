use anyhow_trace::anyhow_trace;

fn source(text: &str) -> anyhow::Result<u64> {
    Ok(text.parse()?)
}

#[anyhow_trace]
pub fn load(text: &str) -> anyhow::Result<u64> {
    let parsed = source(text)?;
    Ok(parsed)
}

#[anyhow_trace]
pub fn read(text: &str) -> anyhow::Result<u64> {
    Ok(source(text)?)
}
