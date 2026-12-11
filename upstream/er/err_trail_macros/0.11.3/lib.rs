pub fn report(failure: &str, count: usize) {
    err_trail::error!(failure = ?failure, "failed");
    err_trail::warn!(request = %failure);
    err_trail::info!("ready: {count}");
    err_trail::debug!(status = failure, count = count);
    err_trail::trace!(target: "server", { state = ?failure }, "step: {}", count);
}
