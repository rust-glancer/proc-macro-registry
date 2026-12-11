use inkwell_internals::llvm_enum;

pub mod ffi {
    pub enum Opcode {
        LLVMAdd,
        LLVMRet,
    }
}

#[llvm_enum(ffi::Opcode)]
#[derive(Clone, Copy)]
pub enum Opcode {
    Add = 4,
    #[llvm_variant(LLVMRet)]
    Return,
}

pub fn convert(input: ffi::Opcode) -> ffi::Opcode {
    Opcode::from(input).into()
}
