use device_register::{EORegister, RERegister, RORegister, RWRegister, Register, WORegister};

const BASE: u16 = 42;

#[derive(RORegister)]
#[register(addr = 1)]
pub struct Reader;

#[derive(WORegister)]
#[register(addr = 2)]
pub struct Writer;

#[derive(RWRegister)]
#[register(addr = 3)]
pub struct ReaderWriter;

#[derive(EORegister)]
#[register(addr = 4)]
pub struct Editor;

#[derive(RERegister)]
#[register(addr = "BASE", ty = "u16")]
pub struct ReaderEditor;

pub const REGISTER_ADDRESS: u16 = ReaderEditor::ADDRESS;
