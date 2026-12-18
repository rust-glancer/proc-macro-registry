#![allow(unexpected_cfgs)]

#[cfg(target_os = "zkvm")]
mod guest {
    const OPCODE: u32 = 0x0b;
    const SHIFT: u32 = 4;

    pub fn register(left: u32, right: u32) -> u32 {
        let result;
        openvm_custom_insn::custom_insn_r!(
            opcode = OPCODE,
            funct3 = 0,
            funct7 = 0,
            rd = Out result,
            rs1 = In left,
            rs2 = In right
        );
        result
    }

    pub fn immediate(value: u32) -> u32 {
        let result;
        openvm_custom_insn::custom_insn_i!(
            opcode = OPCODE,
            funct3 = 0,
            rd = Out result,
            rs1 = In value,
            imm = Const SHIFT
        );
        result
    }
}
