#[derive(try_from_discrim::TryFrom)]
#[repr(u8)]
pub enum Opcode {
    Idle,
    Run = 3,
    Stop,
}

#[derive(try_from_discrim::From)]
#[repr(u8)]
#[from(u8, u16)]
pub enum Status {
    Ready = 0,
    Complete = 1,
    Other { raw: u16 },
}

pub fn decode(code: u8, status: u16) -> (Result<Opcode, u8>, Status) {
    (Opcode::try_from(code), Status::from(status))
}
