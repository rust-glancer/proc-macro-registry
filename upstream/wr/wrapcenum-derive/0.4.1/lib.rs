use std::convert::TryFrom;

use wrapcenum_derive::EnumWrapper;

pub type RawState = u32;

#[allow(non_upper_case_globals)]
const RawState_ON: RawState = 1;

#[allow(non_upper_case_globals)]
const RawState_OFF: RawState = 0;

pub enum NvmlError {
    UnexpectedVariant(RawState),
}

#[derive(EnumWrapper)]
/// States adapted from C.
#[repr(u32)]
#[wrap(c_enum = "RawState")]
pub enum State {
    /// Enabled.
    #[wrap(c_variant = "ON")]
    On,
    #[wrap(c_variant = "OFF")]
    Off,
}

pub fn round_trip(state: &State) -> Result<State, NvmlError> {
    State::try_from(state.as_c())
}
