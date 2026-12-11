#![cfg(all(target_arch = "x86_64", target_os = "linux"))]

use naked_function::naked;

/// Return the passed value.
#[naked]
pub unsafe extern "C" fn identity(value: i32) -> i32 {
    asm!("mov eax, edi", "ret");
}

#[naked]
#[export_name = "naked_witness_identity"]
#[link_section = ".text.naked_witness_identity"]
pub unsafe extern "C-unwind" fn custom_identity(value: i32) -> i32 {
    asm!("mov eax, edi", "ret");
}
