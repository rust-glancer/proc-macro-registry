use std::{future::Future, rc::Rc};

use async_recursion::async_recursion;

#[async_recursion(?Send)]
pub async fn count_local(value: Rc<u32>) -> u32 {
    if *value == 0 {
        return 0;
    }
    count_local(Rc::new(*value - 1)).await + 1
}

#[async_recursion(?Send, Sync)]
pub async fn count_sync(value: u32) -> u32 {
    if value == 0 {
        return 0;
    }
    count_sync(value - 1).await + 1
}

pub fn sync_future() -> impl Future<Output = u32> + Sync {
    count_sync(1)
}

#[async_recursion]
pub async fn count(value: u32) -> u32 {
    if value == 0 {
        return 0;
    }
    count(value - 1).await + 1
}

#[async_recursion(?Send)]
pub async fn sum(items: &[u32]) -> u32 {
    match items.split_first() {
        Some((first, rest)) => *first + sum(rest).await,
        None => 0,
    }
}

pub fn send_future() -> impl Future<Output = u32> + Send {
    count(3)
}
