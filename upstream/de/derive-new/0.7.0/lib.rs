#![allow(dead_code)]

use derive_new::new as New;
use std::marker::PhantomData;

#[derive(New)]
#[new(visibility = "pub(crate)")]
struct Config<T: Clone> {
    #[new(into)]
    name: String,
    value: T,
    #[new(default)]
    revision: u32,
    #[new(value = "3")]
    retries: u8,
    _marker: PhantomData<T>,
}

#[derive(New)]
struct Bits(#[new(into_iter = "bool")] Vec<bool>, #[new(default)] usize);

#[derive(New)]
struct Empty;

fn check() {
    let _: Config<u8> = Config::new("alpha", 1);
    let _: Bits = Bits::new([true, false]);
    let _: Empty = Empty::new();
}

#[derive(derive_new::new)]
pub struct Items<T> {
    #[new(into_iter = "T")]
    pub items: Vec<T>,
}

pub fn from_array() -> Items<u32> {
    Items::new([2, 3])
}
