#![no_std]

#[cfg(all(target_arch = "aarch64", target_os = "none"))]
mod target {
    use core::arch::global_asm;
    use simink_entry_marco::entry;

    #[entry]
    fn start() -> ! {
        loop {}
    }
}
