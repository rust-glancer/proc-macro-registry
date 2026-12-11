extern crate procedurals;

use procedurals::{EnumError, IntoEnum, NewType};

#[derive(IntoEnum)]
pub enum Item {
    Text(String),
    Count(u64),
}

#[derive(Debug, EnumError)]
pub enum EntryError {
    Io(std::io::Error),
    Parse(std::num::ParseIntError),
}

#[derive(NewType)]
pub struct Name(String);

pub fn convert() -> (Item, String) {
    (3u64.into(), Name::from("entry".to_owned()).into())
}
