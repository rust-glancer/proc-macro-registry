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

#[derive(New)]
#[new(visibility = "pub(crate)")]
enum Target<T = u16>
where
    T: Clone,
{
    Idle,
    SomeValue(T, #[new(default)] usize),
    HTTPReply {
        #[new(into)]
        text: String,
        #[new(into_iter = "T")]
        codes: Vec<T>,
    },
}

fn enum_constructors() {
    let _: Target = Target::new_idle();
    let _: Target<u8> = Target::new_some_value(1);
    let reply = Target::new_http_reply("ready", [200u16]);
    let _: Target<u16> = reply;
}
