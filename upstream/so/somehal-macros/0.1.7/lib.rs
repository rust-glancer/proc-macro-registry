#![no_std]

use somehal::setup::{MapError, MmioAddr, MmioOp, MmioRaw};
use somehal::{KernelOp, secondary_entry};

struct Kernel;

impl MmioOp for Kernel {
    fn ioremap(&self, _addr: MmioAddr, _size: usize) -> Result<MmioRaw, MapError> {
        core::unimplemented!()
    }

    fn iounmap(&self, _mmio: &MmioRaw) {}
}

impl KernelOp for Kernel {}

#[someboot::entry(Kernel)]
fn start() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

#[secondary_entry]
fn start_secondary() {
    let _ = meta.cpu_idx;
}

#[someboot::secondary_entry]
fn start_boot_secondary() {
    let _ = meta.cpu_id;
}
