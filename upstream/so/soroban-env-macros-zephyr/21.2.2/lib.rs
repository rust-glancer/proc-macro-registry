use soroban_env_macros_zephyr::generate_env_meta_consts;

generate_env_meta_consts! {
    ledger_protocol_version: 21,
    pre_release_version: 3,
}

pub const VERSION: u64 = INTERFACE_VERSION;
pub const BYTES: [u8; 12] = XDR;
