#[derive(display_enum::Display)]
pub enum Event {
    Idle,
    Pair(u16, u16),
    New {
        id: u32,
    },
    #[ignore_field]
    Ignored(u8),
}

#[derive(display_enum::Display)]
#[ignore_field]
pub enum Status {
    Busy(u32),
}

pub fn describe(event: Event, status: Status) -> (String, String) {
    (event.to_string(), status.to_string())
}
