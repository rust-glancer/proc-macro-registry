use rialo_sol_lang::prelude::*;

const LIMIT: usize = 18;

#[derive(InitSpace)]
pub struct Record {
    pub id: u64,
    #[max_len(LIMIT)]
    pub label: String,
    #[max_len(6, 3)]
    pub grid: Vec<Vec<u8>>,
    pub marker: Option<u16>,
}

pub const RECORD_BYTES: usize = Record::INIT_SPACE;
