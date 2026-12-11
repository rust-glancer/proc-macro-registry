#[cfg(test)]
pub use tokio as rt;

#[cfg(test)]
#[flaky_test::flaky_test(times = 5)]
fn retries() {}

#[cfg(test)]
#[flaky_test::flaky_test(tokio(flavor = "current_thread", crate = "crate::rt"), times = 5)]
async fn async_retries() {
    std::future::ready(()).await;
}
