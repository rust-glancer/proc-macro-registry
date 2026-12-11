use openvm_instructions::LocalOpcode;
use openvm_instructions_derive::LocalOpcode;
use strum_macros::{EnumCount, EnumIter, FromRepr};

#[derive(
    Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, EnumCount, EnumIter, FromRepr, LocalOpcode,
)]
#[opcode_offset = 0x40]
#[repr(usize)]
pub enum Opcode {
    Add,
    Subtract,
}

#[derive(LocalOpcode)]
#[opcode_offset = 0x100]
pub struct SetOpcode(pub Opcode);

pub fn wrapper_position() -> usize {
    SetOpcode::from_usize(1).global_opcode().as_usize()
}
