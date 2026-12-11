use regiface::{register, ReadableRegister, WritableRegister};

#[register(0x02u8)]
#[derive(ReadableRegister, WritableRegister)]
pub struct Status;
