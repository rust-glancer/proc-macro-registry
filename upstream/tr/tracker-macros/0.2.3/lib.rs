pub struct Data;

#[tracker::track]
pub struct State {
    pub count: u32,
    #[tracker::do_not_track]
    pub hidden: u32,
    #[no_eq]
    pub value: Data,
}

pub fn state() -> State {
    let mut state = State {
        count: 0,
        hidden: 0,
        value: Data,
        tracker: 0,
    };
    state.set_count(1);
    state.set_value(Data);
    state
}
