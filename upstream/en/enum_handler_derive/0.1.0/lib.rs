#[derive(enum_handler_derive::EnumHandler)]
pub enum Event {
    Ready,
    Stored(u32),
}

#[derive(enum_handler_derive::EnumHandler)]
#[enum_handler(pass_args_by_ref)]
pub enum BorrowedEvent {
    Ready,
}
