use miraland_program::pubkey::Pubkey;

pub mod preferred {
    miraland_program::declare_id!("11111111111111111111111111111111");
}

pub mod legacy {
    miraland_program::declare_deprecated_id!("11111111111111111111111111111111");
}

pub const KEY: Pubkey = miraland_program::pubkey!("11111111111111111111111111111111");

#[miraland_sdk_macro::wasm_bindgen_stub]
pub struct State {
    #[wasm_bindgen(skip)]
    pub hidden: u32,
}

#[derive(miraland_sdk_macro::CloneZeroed)]
pub struct Message {
    pub tag: u8,
    pub payload: u64,
}

pub fn clone_message(message: &Message) -> Message {
    message.clone()
}
