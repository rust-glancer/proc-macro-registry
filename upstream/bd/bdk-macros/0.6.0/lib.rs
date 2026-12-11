#[cfg(any(target_arch = "wasm32", feature = "async-interface"))]
use async_trait::async_trait;
use bdk_macros::{await_or_block, maybe_async, maybe_await};

#[maybe_async]
pub trait Balance {
    fn amount(&self) -> u32;
}

pub struct Account;

#[maybe_async]
impl Balance for Account {
    fn amount(&self) -> u32 {
        3
    }
}

#[maybe_async]
pub fn read(account: &Account) -> u32 {
    maybe_await!(account.amount())
}

#[maybe_async]
pub fn wait() -> u32 {
    await_or_block!(async { 3 })
}
