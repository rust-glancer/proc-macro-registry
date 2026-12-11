use async_trait::async_trait;
use xtra_proc::{actor, handler};

#[actor]
struct Meter;

#[actor]
impl Meter {
    fn new() -> Self {
        Self
    }

    #[handler]
    async fn total(&self, offset: u32) -> u32 {
        offset
    }
}
