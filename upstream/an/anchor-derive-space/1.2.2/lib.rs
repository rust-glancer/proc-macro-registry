use anchor_lang::prelude::*;

const LIMIT: usize = 18;

#[derive(InitSpace)]
pub struct Record {
    pub id: u64,
    #[max_len(LIMIT)]
    pub label: String,
    #[max_len(6, 3)]
    pub grid: Vec<Vec<u8>>,
    pub marker: Option<u16>,
    #[borsh(skip)]
    pub cache: String,
}

#[derive(InitSpace)]
pub struct Pair<T>(pub [i16; 3], pub T)
where
    T: Space;

#[derive(InitSpace)]
pub enum Flag {
    Off,
    On,
}

pub const RECORD_BYTES: usize = Record::INIT_SPACE;
pub const PAIR_BYTES: usize = Pair::<Flag>::INIT_SPACE;
