use atlas_sdk::pubkey::Pubkey;
use atlas_sdk_macro::{declare_id, pubkeys, CloneZeroed};

declare_id!("11111111111111111111111111111111");
pubkeys!(
    known,
    [
        "11111111111111111111111111111111",
        "SysvarRent111111111111111111111111111111111"
    ]
);

mod legacy {
    atlas_sdk_macro::declare_deprecated_id!(super::ID);
}

#[derive(CloneZeroed)]
pub struct Message {
    pub tag: u8,
    pub body: u64,
}

#[allow(deprecated)]
pub fn addresses() -> (Pubkey, Pubkey, Vec<Pubkey>) {
    (id(), legacy::id(), known())
}
