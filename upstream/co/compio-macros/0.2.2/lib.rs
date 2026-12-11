#[compio::main(event_interval = 8, with_proactor(capacity = 1024))]
pub async fn value() -> usize {
    std::future::ready(42).await
}

#[compio_macros::test]
async fn sample() {
    std::future::ready(()).await;
}

use compio as renamed;

#[compio::main(crate = "renamed")]
async fn alias() -> u32 {
    std::future::ready(42).await
}

pub fn using_explicit_alias() -> u32 {
    alias()
}
