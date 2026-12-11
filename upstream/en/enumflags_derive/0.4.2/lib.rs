use enumflags::BitFlags;
use enumflags_derive::EnumFlags;

#[derive(Clone, Copy, EnumFlags)]
#[repr(u16)]
pub enum Access {
    Read = 1 << 0,
    Write = 1 << 1,
}

pub fn bits() -> BitFlags<Access> {
    Access::Read | Access::Write
}

pub fn active() -> Vec<Access> {
    Access::from_bitflag(bits())
}
