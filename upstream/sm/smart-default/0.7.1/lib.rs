#![allow(dead_code)]

use smart_default::SmartDefault as Def;

fn count() -> u8 {
    7
}

#[derive(Def)]
struct Options<T: Default> {
    #[default(count())]
    count: u8,
    #[default(_code = "vec![2]")]
    flags: Vec<u8>,
    #[default = "name"]
    name: String,
    value: T,
}

#[derive(Def)]
enum Choice {
    #[default]
    On(#[default = 3] u8),
    Off,
}

fn check() {
    let _: Options<String> = Options::default();
    let _: Choice = Choice::default();
}

#[derive(Def)]
enum Mode {
    Other(u32),
    #[default]
    Ready,
    Waiting,
}

pub fn starts_ready() -> bool {
    matches!(Mode::default(), Mode::Ready)
}
