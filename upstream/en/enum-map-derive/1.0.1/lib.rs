#![allow(dead_code)]

use enum_map::Enum as MapKey;

#[derive(MapKey)]
enum Key {
    One,
    Pair(bool, bool),
}

#[derive(MapKey)]
struct Product(bool, bool);

fn check() {
    let _: usize = Key::Pair(true, false).into_usize();
    let _: Key = Key::from_usize(0);
    let _: <Key as enum_map::Enum>::Array<u8> = [0; 5];
    let _: <Product as enum_map::Enum>::Array<u8> = [0; 4];
}
