#![cfg_attr(feature = "bench-example", feature(test))]

#[async_std::main]
pub async fn main() -> std::io::Result<()> {
    std::future::ready(Ok(())).await
}

#[async_std::test]
async fn runs() -> std::io::Result<()> {
    std::future::ready(Ok(())).await
}

#[cfg(feature = "bench-example")]
extern crate test;

#[cfg(feature = "bench-example")]
mod bench {
    use async_std::task;

    #[async_attributes::bench]
    async fn benchmark() {
        std::future::ready(()).await;
    }
}
