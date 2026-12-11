use ohos_enum_macro::EnumFrom;

pub type Raw = i32;
const STATE_ENABLED: Raw = 1;
const SYSTEM_DISABLED: Raw = 2;

#[derive(EnumFrom)]
#[enum_from_config(Raw, "STATE_")]
pub enum State {
    Enabled,
    #[enum_prefix("SYSTEM_")]
    Disabled,
}

pub fn conversions() -> (Raw, State, Option<State>) {
    (
        State::Enabled.into(),
        State::from(SYSTEM_DISABLED),
        State::try_from_raw(STATE_ENABLED),
    )
}
