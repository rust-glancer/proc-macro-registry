#![no_std]

#[cfg(all(target_arch = "arm", target_os = "none"))]
#[rp2040_hal::entry]
fn firmware() -> ! {
    loop {}
}
