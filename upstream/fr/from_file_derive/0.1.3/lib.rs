use from_file::FromFile;
use serde::Deserialize;

#[derive(Deserialize, from_file_derive::FromFile)]
pub struct Settings {
    pub profile: String,
}

#[derive(Deserialize, from_file_derive::FromFile)]
pub enum Mode {
    Fast,
    Safe,
}

pub fn settings(path: &str) -> Settings {
    Settings::from_file(path).expect("valid settings file")
}

pub fn mode(path: &str) -> Mode {
    Mode::from_file(path).expect("valid mode file")
}
