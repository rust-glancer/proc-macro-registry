use bitflag_attr::bitflag;

#[bitflag(u16)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[reserved_bits = 0xf000]
pub enum Mode {
    #[default]
    Read = 1,
    Write = 2,
}

pub fn flags(raw: u16) -> (Mode, Option<Mode>, u16) {
    (
        Mode::default() | Mode::Write,
        Mode::from_bits(raw),
        <Mode as bitflag_attr::Flags>::RESERVED_BITS,
    )
}
