use safer_ffi::layout::ReprC;
use safer_ffi::prelude::derive_ReprC2;
use safer_ffi::{derive_ReprC, ffi_export};

#[derive_ReprC]
#[repr(C)]
pub struct Packet {
    pub size: u32,
    pub ok: bool,
}

#[derive_ReprC2]
#[repr(transparent)]
pub struct Handle(pub u32);

#[ffi_export(rename = "exported_total")]
pub fn sum(a: u32, b: u32) -> u32 {
    a + b
}

pub const EMPTY: safer_ffi::char_p::char_p_ref<'static> = safer_ffi::c!();

pub fn status() -> safer_ffi::char_p::char_p_ref<'static> {
    safer_ffi::c!("ready")
}

const _: extern "C" fn(u32, u32) -> u32 = sum;
const _: fn(&<Packet as ReprC>::CLayout) -> bool = Packet::is_valid;
