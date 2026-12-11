use yuuka::{auto, derive_enum, derive_struct};

derive_struct! {
    pub struct Profile {
        name: String,
        count: usize,
    }
}

derive_enum! {
    pub enum Event {
        Idle,
        Running(u32),
    }
}

pub fn profile(name: String) -> Profile {
    auto!(Profile {
        name: name,
        count: 0
    })
}

pub fn event() -> Event {
    auto!(Event::Running(1))
}
