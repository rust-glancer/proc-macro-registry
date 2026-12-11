use rustyboy_instruction_derive::InstructionImpl;

#[derive(Debug)]
pub enum InstructionType {
    Jump,
}

#[derive(Debug, InstructionImpl)]
#[instruction_struct_name(Instruction)]
pub enum Opcode {
    #[instruction(instruction_type = "Jump", cycles = [4, 2], regs = [], len = 0)]
    Jump,
}

pub fn kind(instruction: &Instruction) -> &Opcode {
    instruction.opcode()
}
