use schema::{DeriveInput, Schema};

#[derive(Schema)]
pub struct Record<T: Copy = u16> {
    pub value: T,
}

#[derive(Schema)]
pub union Word {
    pub unsigned: u32,
    pub signed: i32,
}

pub fn schemas() -> [DeriveInput; 2] {
    [Record::<u16>::schema(), Word::schema()]
}
