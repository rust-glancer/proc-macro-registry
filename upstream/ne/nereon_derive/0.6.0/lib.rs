extern crate nereon;
#[macro_use]
extern crate nereon_derive;

use nereon::{ConversionError, FromValue, Value};

#[derive(FromValue)]
pub struct User {
    pub uid: u32,
    pub name: String,
}

#[derive(FromValue)]
pub struct Coordinates(pub u32, pub u32);

#[derive(FromValue)]
pub enum Mode {
    Default,
    Inline(String),
}
