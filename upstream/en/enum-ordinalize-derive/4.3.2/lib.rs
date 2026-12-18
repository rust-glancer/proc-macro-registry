#![allow(dead_code)]

use enum_ordinalize::Ordinalize;

#[derive(Ordinalize)]
#[repr(i16)]
enum Direction {
    Left = -3,
    Right,
}

#[derive(Ordinalize)]
#[ordinalize(impl_trait = false, variant_count(pub const COUNT))]
#[ordinalize(variants(pub const fn kinds), ordinal(pub const fn number))]
#[ordinalize(from_ordinal(pub const fn parse))]
enum Mode {
    Light,
    Dark,
}

fn check() {
    let _: &[i16] = Direction::VALUES;
    let _: Option<Direction> = Direction::from_ordinal(-2);
    let _: [Mode; Mode::COUNT] = Mode::kinds();
    let _: Option<Mode> = Mode::parse(1i8);
    let _: i8 = Mode::Dark.number();
}
