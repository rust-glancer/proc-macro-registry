#![no_std]

#[cfg(all(any(target_arch = "arm", target_arch = "riscv32"), target_os = "none"))]
#[rp235x_hal::entry]
fn main() -> ! {
    loop {
        ::core::hint::spin_loop();
    }
}
