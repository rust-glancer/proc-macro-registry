use stability::unstable;

#[unstable]
pub struct State {
    pub count: u8,
    private: bool,
}

#[unstable(issue = "https://example.com/issues/1")]
pub fn retry() -> u8 {
    State {
        count: 1,
        private: false,
    }
    .count
}

pub fn internal_retry() -> u8 {
    retry()
}

#[stability::unstable]
pub struct Handle(pub u32, String);

pub(crate) fn handle_parts(handle: Handle) -> (u32, String) {
    (handle.0, handle.1)
}
