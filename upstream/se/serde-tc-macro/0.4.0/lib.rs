use serde_tc::{http::HttpInterface, serde_tc, serde_tc_full, StubCall};

#[serde_tc]
pub trait Read {
    fn name(&self, index: u64) -> String;
}

#[serde_tc_full]
pub trait Remote: Send + Sync {
    async fn name(&self, index: u64) -> String;
}
