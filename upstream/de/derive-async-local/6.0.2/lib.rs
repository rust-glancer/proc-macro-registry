#[derive(async_local::AsContext)]
pub struct State {
    pub inner: async_local::Context<u32>,
    pub label: String,
}

#[async_local::main(flavor = "multi_thread", worker_threads = 2)]
pub async fn main() {
    std::future::ready(()).await;
}

#[async_local::test(flavor = "current_thread")]
async fn check() {
    std::future::ready(()).await;
}
