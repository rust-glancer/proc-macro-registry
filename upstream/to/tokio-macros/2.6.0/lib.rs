use std::io;

use tokio as runtime;

#[cfg_attr(feature = "multi-thread", tokio::main(worker_threads = 2))]
#[cfg_attr(not(feature = "multi-thread"), tokio::main(flavor = "current_thread"))]
pub async fn load(input: String) -> io::Result<String> {
    Ok(std::future::ready(input).await)
}

pub fn load_synchronously(input: String) -> io::Result<String> {
    load(input)
}

#[runtime::main(crate = "runtime", flavor = "local")]
pub async fn local_runtime() -> &'static str {
    let value = runtime::task::spawn_local(async { "witness" });
    value.await.expect("local task to complete")
}

#[cfg(test)]
mod tests {
    use std::{io, time::Duration};

    use super::runtime;

    #[runtime::test(crate = "runtime", start_paused = true)]
    async fn clock_starts_paused() -> io::Result<()> {
        let start = runtime::time::Instant::now();
        let duration = Duration::from_secs(60);
        runtime::time::sleep(duration).await;
        assert_eq!(start.elapsed(), duration);
        Ok(())
    }

    #[cfg(feature = "multi-thread")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn can_use_the_multi_thread_runtime() {
        use tokio::runtime::{Handle, RuntimeFlavor};

        assert_eq!(
            Handle::current().runtime_flavor(),
            RuntimeFlavor::MultiThread
        );
    }

    #[cfg(tokio_unstable)]
    #[tokio::test(flavor = "current_thread", unhandled_panic = "ignore")]
    async fn can_ignore_a_task_panic() {
        let task = tokio::spawn(async { panic!("task panic") });
        assert!(task.await.expect_err("task to panic").is_panic());
    }
}
