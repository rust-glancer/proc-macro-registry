use std::rc::Rc;

#[maybe_async::maybe_async(AFIT)]
#[allow(async_fn_in_trait)]
pub trait Calculate {
    async fn calculate(&self) -> u8;
}

#[maybe_async::maybe_async(AFIT)]
impl Calculate for u8 {
    async fn calculate(&self) -> u8 {
        *self * 2
    }
}

#[maybe_async::must_be_async(?Send)]
pub trait Local {
    async fn get(&self) -> Rc<u8>;
}

#[maybe_async::async_impl(AFIT)]
pub fn selected() -> bool {
    false
}

#[cfg(feature = "sync")]
pub fn selected() -> bool {
    true
}

#[maybe_async::must_be_sync]
pub async fn answer() -> u32 {
    7
}

#[maybe_async::must_be_sync]
pub async fn lookup() -> u32 {
    answer().await
}

const _: fn() -> u32 = lookup;

#[cfg(test)]
mod tests {
    use super::Calculate;

    #[maybe_async::test(feature = "sync", async(not(feature = "sync"), tokio::test))]
    async fn call() {
        assert_eq!(2u8.calculate().await, 4);
    }
}
