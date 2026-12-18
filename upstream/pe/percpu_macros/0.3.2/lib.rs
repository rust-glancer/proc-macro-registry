use core::cell::Cell;
use percpu::def_percpu;

#[def_percpu]
pub static ACTIVE: usize = 0;

#[def_percpu]
pub static DATA: Cell<u64> = Cell::new(0);

pub fn active() -> usize {
    ACTIVE.read_current()
}

pub fn state() -> u64 {
    DATA.with_current(|value| value.get())
}
