use mvutils::{Savable, TryFromString, TryFromStringLegacy};
use mvutils_proc_macro::Savable2;

#[derive(Savable)]
pub struct Record {
    pub count: u32,
    #[unsaved]
    pub cache: Vec<u8>,
}

#[derive(Savable2)]
pub struct Count {
    pub value: u32,
}

#[derive(TryFromString)]
pub enum Mode {
    #[custom("low", "1")]
    Low,
    #[casing(Upper)]
    High,
}

#[derive(TryFromStringLegacy)]
pub enum Legacy {
    LongName,
    #[exclude]
    Hidden,
}

pub fn parse() -> (Mode, Legacy) {
    ("low".parse().unwrap(), "long_name".parse().unwrap())
}
