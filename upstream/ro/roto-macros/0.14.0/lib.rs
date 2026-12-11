use roto::{Context, library};

#[derive(Clone, Context)]
pub struct State {
    /// Last value recorded by the caller.
    pub value: u32,
}

pub fn exports() -> roto::runtime::items::Library {
    library! {
        const BASE: u32 = 5;

        fn add(previous: u32) -> u32 {
            previous + 1
        }
    }
}
