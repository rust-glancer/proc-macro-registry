struct Trace;

impl<T> context_manager::SyncWrapContext<T> for Trace {
    fn new() -> Self {
        Self
    }
}

struct AsyncTrace;

impl<T> context_manager::AsyncWrapContext<T> for AsyncTrace {
    async fn new() -> Self {
        Self
    }
}

#[context_manager::wrap(Trace)]
pub fn count(value: u32) -> u32 {
    value + 1
}

#[context_manager::wrap(Trace)]
pub async fn count_sync_hooks(value: u32) -> u32 {
    count(value)
}

#[context_manager::async_wrap(AsyncTrace)]
pub async fn count_async_hooks(value: u32) -> u32 {
    count(value)
}

#[context_manager::async_wrap(AsyncTrace)]
pub async fn pair<L, R>(left: L, right: R) -> (L, R) {
    (left, right)
}
