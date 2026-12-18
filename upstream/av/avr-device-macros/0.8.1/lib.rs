#![no_std]
#![cfg(target_arch = "avr")]
#![feature(abi_avr_interrupt)]

#[avr_device::entry]
fn start() -> ! {
    loop {}
}

#[avr_device::interrupt(atmega328p)]
fn TIMER0_OVF() {}
