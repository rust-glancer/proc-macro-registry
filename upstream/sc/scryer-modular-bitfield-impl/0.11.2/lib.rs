use scryer_modular_bitfield::Specifier;

#[derive(scryer_modular_bitfield::BitfieldSpecifier)]
#[bits = 3]
pub enum Choice {
    Left = 0,
    Right = 5,
    Other = 6,
}

pub const WIDTH: usize = Choice::BITS;
