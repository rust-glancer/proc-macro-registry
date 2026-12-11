use pyc_editor::v310::opcodes::Opcode;

pub fn opcode_roundtrip(value: u8) -> u8 {
    Opcode::from(value).into()
}
