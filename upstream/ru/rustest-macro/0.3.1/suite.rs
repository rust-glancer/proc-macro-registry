use rustest::{fixture, main, test};

fn skip() -> bool {
    false
}

#[fixture(name = Number, scope = global)]
fn setup() -> u32 {
    7
}

#[test(ignore = skip)]
fn check(number: Number) {
    assert_eq!(*number, 7);
}

#[main]
fn main() {}
