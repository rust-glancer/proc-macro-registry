use enum_utils::{FromStr, IterVariants, ReprFrom, TryFromRepr};
use std::convert::TryFrom;

#[derive(Clone, FromStr, IterVariants, ReprFrom, TryFromRepr)]
#[repr(u8)]
#[enumeration(case_insensitive)]
pub enum State {
    #[enumeration(rename = "go", alias = "start")]
    Begin = 4,
    #[enumeration(skip)]
    Between = 6,
    End,
}

pub fn states() -> (Vec<State>, Result<State, ()>, Result<State, ()>, u8) {
    (
        State::iter().collect(),
        "GO".parse(),
        State::try_from(7),
        State::Begin.into(),
    )
}
