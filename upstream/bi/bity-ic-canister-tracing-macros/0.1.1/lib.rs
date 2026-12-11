#[bity_ic_canister_tracing_macros::trace]
pub fn count(limit: u32) -> u32 {
    limit + 1
}

#[bity_ic_canister_tracing_macros::trace]
async fn ready() -> bool {
    std::future::ready(true).await
}
