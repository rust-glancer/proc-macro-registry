use enum_unit::EnumUnit;

#[derive(EnumUnit)]
pub enum Item {
    First(u8),
    Second { data: String },
    End,
}

#[derive(EnumUnit)]
pub struct Pair(u16, String);

pub fn flags(value: Item) -> (ItemUnit, PairUnit) {
    (value.into(), PairUnit::F0 | PairUnit::F1)
}
