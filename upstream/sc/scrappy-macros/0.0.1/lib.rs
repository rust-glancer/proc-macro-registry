#[scrappy_rt::main]
pub async fn start() -> u32 {
    std::future::ready(3).await
}

#[scrappy_rt::test]
async fn check() {
    std::future::ready(()).await;
}
