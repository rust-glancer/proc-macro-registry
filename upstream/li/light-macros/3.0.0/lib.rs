use light_macros::{pubkey, pubkey_array};
use light_sdk::{derive_light_cpi_signer, derive_light_cpi_signer_pda, CpiSigner};
use solana_program::pubkey::Pubkey;

pub const SIGNER: CpiSigner =
    derive_light_cpi_signer!("SySTEM1eSU2p4BGQfQpimFEWWSC1XDFeun3Nqzz3rT7");
pub const SIGNER_ADDRESS: ([u8; 32], u8) =
    derive_light_cpi_signer_pda!("SySTEM1eSU2p4BGQfQpimFEWWSC1XDFeun3Nqzz3rT7");
pub const KEY: Pubkey = pubkey!("cmtDvXumGCrqC1Age74AVPhSRVXJMd8PJS91L8KbNCK");
pub const KEY_BYTES: [u8; 32] = pubkey_array!("cmtDvXumGCrqC1Age74AVPhSRVXJMd8PJS91L8KbNCK");
