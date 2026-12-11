use std::future::Future;

#[fred_macros::rm_send_if(feature = "local")]
pub fn work<T>() -> impl Future<Output = Option<T>> + Send + Sync {
    async { None }
}

#[fred_macros::rm_send_if(any(feature = "local", target_os = "wasi"))]
pub async fn run() -> impl Clone + Sync {
    ()
}
