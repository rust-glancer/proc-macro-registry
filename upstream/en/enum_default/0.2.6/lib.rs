use enum_default::EnumDefault;

#[derive(EnumDefault)]
pub enum State {
    New,
    Ready,
}

#[derive(EnumDefault)]
pub enum Sample<T> {
    Data(T),
    #[default]
    Ready,
}

pub fn defaults() -> (State, Sample<String>) {
    (State::default(), Sample::default())
}
