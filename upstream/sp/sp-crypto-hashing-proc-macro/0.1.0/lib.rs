use sp_core_hashing_proc_macro::*;
pub const BLAKE2B_64: [u8; 8] = blake2b_64!(prefix, b"content", [1, 2]);
pub const BLAKE2B_256: [u8; 32] = blake2b_256!(prefix, b"content", [1, 2]);
pub const BLAKE2B_512: [u8; 64] = blake2b_512!(prefix, b"content", [1, 2]);
pub const TWOX_64: [u8; 8] = twox_64!(prefix, b"content", [1, 2]);
pub const TWOX_128: [u8; 16] = twox_128!(prefix, b"content", [1, 2]);
pub const KECCAK_256: [u8; 32] = keccak_256!(prefix, b"content", [1, 2]);
pub const KECCAK_512: [u8; 64] = keccak_512!(prefix, b"content", [1, 2]);
pub const SHA2_256: [u8; 32] = sha2_256!(prefix, b"content", [1, 2]);
