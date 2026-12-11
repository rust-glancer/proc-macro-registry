#[maybe_async_cfg2::maybe(
    keep_self,
    sync(key = "blocking", feature = "sync"),
    async(key = "nonblocking", not(feature = "sync"))
)]
pub async fn choice() -> u8 {
    3
}

#[maybe_async_cfg2::maybe(
    keep_self,
    sync(key = "blocking", feature = "sync"),
    async(key = "nonblocking", not(feature = "sync"))
)]
pub struct Mode {
    #[maybe_async_cfg2::only_if(key = "blocking")]
    pub blocking: bool,
    #[maybe_async_cfg2::remove_if(key = "blocking")]
    pub concurrent: bool,
}

#[maybe_async_cfg2::remove]
struct Selected;
pub struct Selected;
