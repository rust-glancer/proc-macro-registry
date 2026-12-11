use itsuki::{define_zero_indexed_enum, zero_indexed_enum, ZeroIndexedEnum};

define_zero_indexed_enum! {
    Move => [Forward, Back]
}

#[zero_indexed_enum]
enum Choice {
    First,
    Second,
}

#[derive(Clone, Copy, ZeroIndexedEnum)]
pub enum Position {
    Left = 3,
    Right,
}

pub fn next_choices() -> (Move, Choice, Position) {
    (
        Move::Back.next(),
        Choice::First.prev(),
        Position::Left.next(),
    )
}
