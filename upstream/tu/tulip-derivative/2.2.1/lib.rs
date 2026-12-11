#![allow(dead_code)]

use std::{collections::hash_map::DefaultHasher, hash::Hash};
use tulip_derivative::Derivative as Configure;

#[derive(Configure)]
#[derivative(
    Clone(clone_from = "true"),
    Copy,
    Debug,
    Default(new = "true"),
    Hash,
    PartialEq,
    Eq,
    PartialOrd,
    Ord
)]
struct Number(u8);

struct Opaque;

#[derive(Configure)]
#[derivative(Default(bound = ""))]
struct Storage<T>(Option<T>);

#[derive(Configure)]
#[derivative(Debug)]
struct Hidden {
    value: u8,
    #[derivative(Debug(ignore))]
    hidden: Opaque,
}

fn clone_value(value: &u8) -> u8 {
    value + 1
}

#[derive(Configure)]
#[derivative(Clone, Default)]
enum Choice {
    #[derivative(Default)]
    Start(#[derivative(Default(value = "4"), Clone(clone_with = "clone_value"))] u8),
    End,
}

fn check(mut number: Number) {
    let _: Number = Number::new();
    let _ = format!("{number:?}");
    let _: Number = number;
    number.clone_from(&Number(1));
    let _: bool = number < Number(2);
    let _: std::cmp::Ordering = number.cmp(&Number(2));
    number.hash(&mut DefaultHasher::new());
    let _: Storage<Opaque> = Storage::default();
    let _: Choice = Choice::default();
}
