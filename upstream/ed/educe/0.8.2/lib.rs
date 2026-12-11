#![allow(dead_code)]

use educe::Educe as Configure;
use std::{collections::hash_map::DefaultHasher, hash::Hash};

#[derive(Configure)]
#[educe(Clone, Copy, Debug, Default(new), PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Number(u8);

#[derive(Configure)]
#[educe(Deref, DerefMut)]
struct Wrap<T> {
    field: bool,
    #[educe(Deref, DerefMut)]
    value: T,
}

#[derive(Configure)]
#[educe(Into(u8))]
struct ByFrom(u8);

#[derive(Configure)]
#[educe(Into(u8, into))]
struct ByInto(u8);

#[derive(Configure)]
#[educe(Default(bound(false)))]
struct Nothing<T>(Option<T>);

fn clone_field(value: &u8) -> u8 {
    *value
}

#[derive(Configure)]
#[educe(Clone)]
struct Callback(#[educe(Clone(method(clone_field)))] u8);

fn check(mut wrapper: Wrap<u8>) {
    let number = Number::new();
    let _: Number = number;
    let _: bool = number < Number(2);
    let _: String = format!("{number:?}");
    number.hash(&mut DefaultHasher::new());
    *wrapper = 1;
    let _: u8 = ByFrom(1).into();
    let _: u8 = ByInto(1).into();
    let _: Nothing<std::fs::File> = Nothing::default();
    let _: Callback = Callback(1).clone();
}

#[derive(Configure)]
#[educe(Default(expr(7u8), new(true)))]
struct Config(u8);

impl From<u8> for Config {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

#[test]
fn literal_default_uses_conversion() {
    assert_eq!(Config::new().0, 7);
}
