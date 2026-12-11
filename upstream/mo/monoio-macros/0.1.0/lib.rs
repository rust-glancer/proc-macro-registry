#[monoio::main(driver = "legacy", timer = true, entries = 64)]
pub async fn launch() -> u32 {
    42
}

#[monoio::main(driver = "legacy", workers = 2)]
pub async fn launch_workers() {
    std::hint::black_box(1);
}

const _: fn() = launch_workers;

#[monoio::test(driver = "legacy")]
async fn one_driver() {
    assert!(std::future::ready(true).await);
}

#[monoio::test_all]
async fn both_drivers() {
    assert!(std::future::ready(true).await);
}
