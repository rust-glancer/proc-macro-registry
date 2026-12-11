use enum_procs::{AutoFrom, PartialEqVariant};

#[derive(AutoFrom, PartialEqVariant)]
pub enum Mode {
    Flag(bool),
    Text(String),
    Empty,
}

pub fn query() -> (Mode, bool) {
    (Mode::from("text"), Mode::from(true) == Mode::from(false))
}
