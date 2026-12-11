use target_lexicon::Triple;
use target_lexicon_macros::triple;

pub const X86_64_UNKNOWN_LINUX_GNU: Triple = triple!("x86_64-unknown-linux-gnu");
pub const X86_64_UNKNOWN_LINUX_MUSL: Triple = triple!("x86_64-unknown-linux-musl");
pub const AARCH64_UNKNOWN_LINUX_GNU: Triple = triple!("aarch64-unknown-linux-gnu");
pub const X86_64_PC_WINDOWS_MSVC: Triple = triple!("x86_64-pc-windows-msvc");
pub const X86_64_PC_WINDOWS_GNU: Triple = triple!("x86_64-pc-windows-gnu");
pub const AARCH64_PC_WINDOWS_MSVC: Triple = triple!("aarch64-pc-windows-msvc");
pub const AARCH64_APPLE_DARWIN: Triple = triple!("aarch64-apple-darwin");
pub const X86_64_APPLE_DARWIN: Triple = triple!("x86_64-apple-darwin");
pub const WASM32_UNKNOWN_UNKNOWN: Triple = triple!("wasm32-unknown-unknown");
pub const WASM32_WASI: Triple = triple!("wasm32-wasi");
pub const X86_64_UNKNOWN_FREEBSD: Triple = triple!("x86_64-unknown-freebsd");
