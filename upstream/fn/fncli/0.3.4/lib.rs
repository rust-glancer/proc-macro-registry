use std::path::PathBuf;

#[fncli::cli]
pub fn entry(count: u32, destination: PathBuf) -> Result<(), std::io::Error> {
    let _ = (count, destination);
    Ok(())
}

#[fncli::cli]
pub async fn prepared(label: String) {
    std::future::ready(label).await;
}
