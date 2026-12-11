use big_enum_set::{BigEnumSet, BigEnumSetType};

#[derive(BigEnumSetType)]
pub enum Flag {
    Small = 0,
    Large = 65,
}

pub fn flags() -> BigEnumSet<Flag> {
    Flag::Small | Flag::Large
}
