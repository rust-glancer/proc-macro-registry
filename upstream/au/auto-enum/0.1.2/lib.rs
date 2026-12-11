use auto_enum::{auto_enum, enum_flags};

#[auto_enum(u16, checked)]
pub enum Direction {
    Left = 2,
    Right = 5,
}

#[enum_flags(u8)]
pub enum Access {
    READ = 1,
    WRITE = 1 << 1,
}

pub fn direction(value: u16) -> Option<Direction> {
    Direction::from_u16(value)
}

pub fn checked(value: u16) -> Option<Direction> {
    <Direction as checked_enum::CheckedEnum>::try_from_storage(value)
}

pub fn access() -> bool {
    let mut access = Access::READ | Access::WRITE;
    access.clear(Access::WRITE);
    access.is_set(Access::READ) && access.validate()
}
