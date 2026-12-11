#[derive(potk_macros::PotkAddAssign)]
pub struct Counters {
    pub total: u64,
    pub omitted: u8,
}

#[derive(potk_macros::EnumCode)]
#[enum_code(u8)]
pub enum Phase {
    Ready,
    Waiting(u16),
    Failed { detail: String },
}

pub fn ready() -> Option<Phase> {
    Phase::from_enum_code(0)
}

#[potk_macros::enum_int(u16)]
#[derive(Default)]
pub enum Code {
    #[default]
    DefaultCode = 2,
    Ready,
}

pub fn parse_code(value: u16) -> Code {
    value.into()
}
