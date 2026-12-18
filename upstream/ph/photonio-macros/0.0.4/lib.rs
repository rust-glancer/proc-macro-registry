#[photonio::main(num_threads = 2)]
pub async fn task() -> u32 {
    7
}

#[photonio::test(num_threads = 2)]
async fn async_check() {
    assert_eq!(7, std::future::ready(7).await);
}
