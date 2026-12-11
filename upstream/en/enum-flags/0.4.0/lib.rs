use enum_flags::enum_flags;

#[enum_flags]
pub enum Flags {
    Empty,
    Read = 1,
    Write = 2,
    Exec,
}

#[enum_flags]
#[repr(u8)]
#[derive(Clone, Copy)]
pub enum State {
    Empty = 0,
    Ready = 1,
}
