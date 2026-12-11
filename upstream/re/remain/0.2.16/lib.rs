#![allow(dead_code)]

#[remain::sorted]
enum Error {
    Alpha,
    #[remain::unsorted]
    Unknown(u8),
    Beta,
}

#[remain::sorted]
struct Item {
    alpha: u8,
    #[unsorted]
    unknown: u8,
    beta: u8,
}

#[remain::check]
fn code(value: Error) -> u8 {
    #[sorted]
    match value {
        Error::Alpha => 1,
        Error::Beta => 2,
        Error::Unknown(code) => code,
    }
}

#[remain::check]
pub fn inspect_state(value: u8) {
    #[remain::sorted]
    match value {
        _ => (),
    }
}
