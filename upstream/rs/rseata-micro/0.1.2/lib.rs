#[rseata_micro::global_transaction("updates")]
pub async fn apply(id: u64) -> anyhow::Result<u64> {
    Ok(id + 1)
}
