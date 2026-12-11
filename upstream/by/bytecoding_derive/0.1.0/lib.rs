use bytecoding::{Bytecode, DecodeError};

#[derive(Bytecode)]
pub struct Header {
    pub length: u16,
    #[bytecode(skip)]
    pub debug: bool,
}

#[derive(Bytecode)]
#[bytecode(type = u16)]
pub enum Opcode {
    #[bytecode(code = 3)]
    Halt,
}

pub fn decode_header(mut bytes: &[u8]) -> Result<Header, DecodeError> {
    Header::decode(&mut bytes)
}
