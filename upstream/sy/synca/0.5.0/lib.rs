#[synca::synca(
    #[cfg(all())]
    pub mod asynchronous {},
    #[cfg(all())]
    pub mod synchronous {
        sync!();
    }
)]
mod source {
    pub async fn value() -> u32 {
        7
    }
}

pub async fn verify() {
    assert_eq!(asynchronous::value().await, synchronous::value());
}
