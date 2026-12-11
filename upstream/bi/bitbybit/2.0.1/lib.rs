use arbitrary_int::{u1, u2};
use bitbybit::{bitenum, bitfield};

#[bitfield(u16)]
pub struct Word {
    #[bit(0, r)]
    ready: bool,
    #[bit(1, w)]
    clear: bool,
    #[bits(8..=15, rw)]
    byte: u8,
}

const INITIAL: u8 = 0;

#[bitfield(u8, default = INITIAL)]
pub struct Switches {
    #[bit(0, rw, stride = 1)]
    switches: [bool; 8],
}

#[bitenum(u2)]
pub enum Partial {
    Off = 0,
    On = 1,
}

#[bitenum(u1, exhaustive = true)]
pub enum Complete {
    Off = 0,
    On = 1,
}

pub fn signatures(word: &mut Word, flag: bool) -> (bool, u16, u1, Result<Partial, u2>) {
    word.set_clear(flag);
    let switches = Switches::default().with_switches(1, flag);
    let complete = Complete::new_with_raw_value(u1::new(1));
    let partial = Partial::new_with_raw_value(u2::new(1));
    (
        switches.switches(1) && word.ready(),
        word.with_byte(1).raw_value(),
        complete.raw_value(),
        partial,
    )
}
