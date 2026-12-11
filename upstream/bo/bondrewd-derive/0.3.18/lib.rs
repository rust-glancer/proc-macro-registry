use bondrewd::{BitfieldEnum, Bitfields};

#[derive(Bitfields)]
#[bondrewd(default_endianness = "be")]
pub struct Flags {
    pub ready: bool,
    #[bondrewd(bit_length = 7)]
    pub count: u8,
    pub sequence: u16,
}

#[derive(BitfieldEnum)]
#[repr(u8)]
#[bondrewd_enum(u8, partial_eq)]
pub enum State {
    Idle = 4,
    Active = 7,
    Unknown(u8),
}

pub fn pack(flags: Flags) -> [u8; 3] {
    let mut packed = flags.into_bytes();
    let sequence: u16 = Flags::read_sequence(&packed);
    Flags::write_sequence(&mut packed, sequence);
    packed
}

pub fn convert(input: u8) -> (u8, bool) {
    let state = State::from_primitive(input);
    let is_idle = state == 4;
    (state.into_primitive(), is_idle)
}
