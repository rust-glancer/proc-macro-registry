use kuknos_soroban_env_macros_tmp::generate_env_meta_consts;

generate_env_meta_consts! {
    ledger_protocol_version: 20,
    pre_release_version: 1,
}

pub const VERSION: u64 = INTERFACE_VERSION;
pub const META: [u8; 12] = XDR;
