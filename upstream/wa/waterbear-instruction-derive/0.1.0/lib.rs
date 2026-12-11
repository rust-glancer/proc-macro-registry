extern crate waterbear_instruction_derive;

use waterbear_instruction_derive::Instruction;

#[derive(Instruction)]
pub enum Op<Ex, IM> {
    #[instr = "00000001"]
    Nop,
    #[instr = "00000010 [a7][a6][a5][a4][a3][a2][a1][a0] [b7][b6][b5][b4][b3][b2][b1][b0]"]
    Jump(Ex, IM),
}

pub fn size(op: &Op<i32, u8>) -> usize {
    op.size()
}
