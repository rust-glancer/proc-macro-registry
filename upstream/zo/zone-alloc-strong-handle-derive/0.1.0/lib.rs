use zone_alloc::{Handle, StrongHandle, StrongRegistry};
use zone_alloc_strong_handle_derive::StrongHandle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, StrongHandle)]
pub struct AssetHandle(Handle);

pub fn raw_handle(h: AssetHandle) -> Handle {
    h.handle()
}

pub fn registry() -> StrongRegistry<AssetHandle, String> {
    StrongRegistry::new()
}
