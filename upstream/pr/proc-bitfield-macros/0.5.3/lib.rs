use proc_bitfield::{bitfield, bits, set_bits, with_bits, ConvRaw, UnwrapBits};

bitfield! {
    pub struct Header(pub u16) {
        pub ready: bool @ 0,
        pub width: u8 @ 1..=8,
    }
}

#[repr(u8)]
#[derive(ConvRaw, UnwrapBits)]
pub enum Mode {
    Quiet,
    Loud,
}

pub fn first_byte(flags: u16) -> u8 {
    bits!(flags, u8 @ 0..=7)
}

pub fn update(flags: u16, value: u8) -> u16 {
    with_bits!(flags, 2; 6 = value)
}

pub fn assign(flags: &mut u16, value: u8) {
    set_bits!(*flags, 1..4 = value);
}
