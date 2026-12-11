pub mod mir {
    pub mod stack {
        pub enum BytecodeInfo {
            FieldlessEnum { variant_count: usize },
        }

        pub trait Bytecode: Sized {
            const INFO: BytecodeInfo;
            fn unfolding_code(&self) -> Option<std::num::NonZeroU8>;
            fn from_unfolding_code(code: u8) -> Option<Self>;
            fn to_bytes(&self, out: &mut Vec<u8>) -> usize;
            fn from_bytes(buf: &[u8]) -> Option<(&[u8], Self)>;
        }
    }
}

#[derive(mbot_proc_macro_helpers::Bytecode)]
pub enum Register {
    Short = 6,
    Long = 9,
}

pub fn decode(bytes: &[u8]) -> Option<(&[u8], Register)> {
    <Register as mir::stack::Bytecode>::from_bytes(bytes)
}
