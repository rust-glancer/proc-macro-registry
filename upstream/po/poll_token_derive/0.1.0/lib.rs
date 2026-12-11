pub trait PollToken {
    fn as_raw_token(&self) -> u64;
    fn from_raw_token(data: u64) -> Self;
}

#[derive(poll_token_derive::PollToken)]
pub enum Token {
    Wake,
    Timer(u16),
    Signal { pid: u32 },
}
