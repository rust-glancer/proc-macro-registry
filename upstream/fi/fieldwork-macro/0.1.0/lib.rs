use fieldwork_macro::with_;

pub struct State {
    count: u32,
}

pub fn count(state: State) -> u32 {
    with_!(state, { fields { copy count } body { state.count } })
}

pub fn read(state: State) -> u32 {
    with_!(state, { methods { read(copy count) -> u32 { count } } body { state.read() } })
}
