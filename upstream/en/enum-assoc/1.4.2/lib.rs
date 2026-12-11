use enum_assoc::Assoc;

#[derive(Assoc)]
#[func(pub const fn value(&self) -> u8)]
pub enum Reply {
    #[assoc(value = 4)]
    Ping,
    #[assoc(value = 5)]
    Pong,
}

#[derive(Assoc)]
#[func(pub fn from_code(code: u8) -> Option<Self>)]
pub enum Status {
    #[assoc(from_code = 0 | 1)]
    Ready,
    #[assoc(from_code = 2)]
    Busy,
}

pub fn mapping(reply: Reply) -> (u8, Option<Status>) {
    (reply.value(), Status::from_code(reply.value()))
}

#[derive(Assoc)]
#[func(pub fn right(&self) -> u32)]
pub enum Pair {
    #[assoc(right = *_1)]
    Both(u32, u32),
}

pub fn right(pair: Pair) -> u32 {
    pair.right()
}
