pub use tokio as runtime;

#[tokio_shared_rt_macro::main(flavor = "multi_thread", worker_threads = 2)]
pub async fn worker_pool() {
    std::future::ready(()).await;
}

#[tokio_shared_rt_macro::main_rt(flavor = "current_thread", crate = "runtime")]
pub async fn current_thread() {
    std::future::ready(()).await;
}

#[cfg(test)]
#[tokio_shared_rt::test(shared = false, crate = "crate::runtime", start_paused = true)]
async fn private_test() {
    std::future::ready(()).await;
}

#[cfg(test)]
#[tokio_shared_rt_macro::test_rt(shared)]
async fn shared_test() {
    std::future::ready(()).await;
}
