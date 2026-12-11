use enum_bitset::EnumBitset;

#[derive(Clone, EnumBitset)]
pub enum Flag {
    Red,
    Blue,
}

pub fn flags() -> FlagSet {
    Flag::Red.as_bitset()
}

#[derive(Clone, EnumBitset)]
#[bitset(name = ModeMask)]
pub enum Access {
    Read,
    Write,
}

pub fn mode_mask() -> ModeMask {
    Access::Read.as_bitset()
}
