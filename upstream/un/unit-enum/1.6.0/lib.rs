#![no_std]

use unit_enum::UnitEnum;

#[derive(UnitEnum)]
pub enum Status {
    New = -1,
    Ready,
    Done = 8,
}

#[derive(UnitEnum)]
#[repr(C, u16)]
pub enum Item {
    New = 3,
    #[unit_enum(other)]
    Other(u16),
    Ready = 5,
}

pub const FIRST: &'static str = Status::New.name();
pub const UNKNOWN: Item = Item::from_discriminant(10);
pub const FIELD_COUNT: usize = Item::len();

pub fn ordinal(item: &Item) -> (usize, u16) {
    (item.ordinal(), item.discriminant())
}
