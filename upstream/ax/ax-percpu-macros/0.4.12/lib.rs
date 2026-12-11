use ax_percpu::{CpuPin, def_percpu};

#[def_percpu]
pub static COUNTER: u64 = 0;

pub struct Slot(u32);

impl Slot {
    const fn empty() -> Self {
        Slot(0)
    }
}

#[def_percpu]
pub(crate) static OBJECT: Slot = Slot::empty();

pub fn sample(pin: &CpuPin<'_>) -> (u64, u32) {
    (
        COUNTER.read_current(pin),
        OBJECT.with_current(pin, |slot| slot.0),
    )
}
