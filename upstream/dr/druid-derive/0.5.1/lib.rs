use druid::{Data, Lens};

#[derive(Clone, Data, Lens)]
pub struct AppState {
    pub count: u32,
    #[data(eq)]
    #[lens(name = "display_label")]
    pub label: String,
    #[data(ignore)]
    #[lens(ignore)]
    pub scratch: String,
}

#[derive(Clone, PartialEq, druid_derive::Data)]
pub enum Status {
    Ready,
    Working,
}

pub fn count(state: &AppState) -> u32 {
    AppState::count.with(state, |count| *count)
}
