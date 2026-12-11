use sc_tracing::prefix_logs_with;

#[prefix_logs_with(name)]
pub fn synchronous(name: &str) -> usize {
    name.len()
}

#[prefix_logs_with("Worker")]
pub async fn asynchronous() -> usize {
    1
}
