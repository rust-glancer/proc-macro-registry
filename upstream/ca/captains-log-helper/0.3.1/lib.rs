#[captains_log::logfn]
pub fn retry(attempt: usize) -> usize {
    attempt + 1
}

#[captains_log::logfn(warn)]
pub async fn check() {
    std::future::ready(()).await;
}
