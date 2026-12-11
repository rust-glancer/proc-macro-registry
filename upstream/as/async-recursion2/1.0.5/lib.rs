#[async_recursion2::async_recursion]
pub async fn depth(value: u32) -> u32 {
    if value == 0 {
        0
    } else {
        1 + depth(value - 1).await
    }
}

#[async_recursion2::async_recursion(?Send, ?Sync)]
pub async fn local_depth(value: u32) -> u32 {
    if value == 0 {
        0
    } else {
        1 + local_depth(value - 1).await
    }
}
