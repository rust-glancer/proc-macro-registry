use canonical::Canon;
use canonical_derive::Canon;

#[derive(Canon)]
pub struct Pair {
    pub x: u16,
    pub y: u32,
}

#[derive(Canon)]
pub enum Message {
    Ready,
    Data(u16),
    More { key: u32 },
}

pub fn sizes(pair: Pair, message: Message) -> (usize, usize) {
    (pair.encoded_len(), message.encoded_len())
}
