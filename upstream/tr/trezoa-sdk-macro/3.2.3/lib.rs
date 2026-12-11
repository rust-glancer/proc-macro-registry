pub mod sdk_id {
    trezoa_sdk::declare_id!("11111111111111111111111111111111");
}

pub mod sdk_old_id {
    trezoa_sdk::declare_deprecated_id!("11111111111111111111111111111111");
}

pub mod program_id {
    trezoa_program::declare_id!("11111111111111111111111111111111");
}

pub mod program_old_id {
    trezoa_program::declare_deprecated_id!("11111111111111111111111111111111");
}

pub const SDK_KEY: trezoa_sdk::pubkey::Pubkey =
    trezoa_sdk::pubkey!("11111111111111111111111111111111");
pub const PROGRAM_KEY: trezoa_program::pubkey::Pubkey =
    trezoa_program::pubkey!("11111111111111111111111111111111");

trezoa_sdk::pubkeys!(a_key, ["11111111111111111111111111111111"]);
trezoa_sdk::pubkeys!(
    keys,
    [
        "11111111111111111111111111111111",
        "ComputeBudget111111111111111111111111111111"
    ]
);

#[derive(Copy, trezoa_sdk_macro::CloneZeroed)]
pub struct Counter {
    pub flags: u8,
    pub value: u32,
}

#[trezoa_sdk_macro::wasm_bindgen_stub]
pub struct Status {
    #[wasm_bindgen(getter_with_clone)]
    pub value: String,
}
