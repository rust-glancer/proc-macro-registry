#![cfg_attr(target_os = "none", no_std)]

pub const ADDRESS_LOAD: &str = kasm_aarch64::adr_l!(x0, "system_table");

#[cfg(all(target_arch = "aarch64", target_os = "none"))]
mod aarch64 {
    kasm_aarch64::def_dcache_inval_poc!();

    #[kasm_aarch64::aarch64_trap_handler(kind = "irq")]
    pub fn handle_irq(_frame: *mut u8) {}

    pub fn exports() -> (unsafe extern "C" fn(usize, usize), unsafe extern "C" fn()) {
        (__dcache_inval_poc, handle_irq)
    }
}
