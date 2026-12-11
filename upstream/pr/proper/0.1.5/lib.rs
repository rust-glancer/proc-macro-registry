use std::convert::TryFrom;

use proper::Prim;

#[derive(Prim)]
pub struct Count(u16);

#[derive(Prim)]
#[prim(ty = "i16")]
pub enum Status {
    Ready = 2,
    Done,
}

pub fn convert(value: u8, status: i8) -> (u32, Result<Status, ()>) {
    (u32::from(Count::from(value)), Status::try_from(status))
}
