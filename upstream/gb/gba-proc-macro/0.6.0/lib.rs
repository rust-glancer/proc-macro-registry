use gba_proc_macro::{entry, phantom_fields};

#[entry]
fn run() -> ! {
    loop {}
}

#[derive(Clone, Copy)]
#[repr(u32)]
pub enum Mode {
    Zero,
    One,
    Two,
}

#[derive(Clone, Copy)]
pub struct Control(u32);

impl Control {
    phantom_fields! {
        self.0: u32,
        mode: 0-2=Mode<Zero, One, Two>,
        enabled: 3,
        level: 6-7,
        secondary: 10-12=Mode<Zero, One, Two>,
    }
}
