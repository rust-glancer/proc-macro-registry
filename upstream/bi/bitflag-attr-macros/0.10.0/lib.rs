#[bitflag::bitflag(u8)]
#[derive(Clone, Copy, PartialEq, Eq, Default)]
#[extra_valid_bits = 0x80]
pub enum Flags {
    #[default]
    Read = 1,
    Write = 2,
}

pub const READ_WRITE: u8 = Flags::Read.union(Flags::Write).bits();
