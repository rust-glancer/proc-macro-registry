use comn_pms::{_suffix, make};

pub struct State(u32);

impl State {
    fn new() -> Self {
        Self(42)
    }
}

make!(State: Send, Default, Sync);

pub fn witness() -> u32 {
    let item_12 = State::default().0;
    _suffix!(item, 12)
}
