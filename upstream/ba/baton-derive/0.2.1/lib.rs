#[derive(baton::Baton)]
pub struct State {
    pub sequence: u32,
    label: String,
}

pub fn split(state: State) -> (StateSend, StateRecv) {
    state.baton()
}
