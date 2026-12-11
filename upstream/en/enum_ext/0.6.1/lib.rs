use enum_ext::{enum_ext, enum_extend};

enum_ext! {
    pub enum Phase {
        Start,
        Finish,
    }
}

#[enum_extend(IntType = "u16")]
pub enum Reply {
    Open = 10,
    Closed = 20,
}

pub fn phase() -> (&'static Phase, usize) {
    (Phase::Start.next(), Phase::count())
}

pub fn reply(value: u16) -> Option<Reply> {
    Reply::from_u16(value)
}
