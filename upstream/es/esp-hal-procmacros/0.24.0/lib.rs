#![no_std]

#[cfg(all(target_os = "none", target_arch = "riscv32"))]
mod firmware {
    use esp_hal::interrupt::{InterruptHandler, Priority};

    #[esp_hal::handler(priority = Priority::Priority2)]
    pub fn timer() {}

    #[esp_hal::ram]
    pub fn convert(n: u32) -> u32 {
        n + 1
    }

    #[esp_hal::ram]
    pub static TABLE: [u8; 1] = [1];

    const _: InterruptHandler = timer;
    const _: fn(u32) -> u32 = convert;

    #[esp_hal::main]
    fn main() -> ! {
        loop {}
    }
}
