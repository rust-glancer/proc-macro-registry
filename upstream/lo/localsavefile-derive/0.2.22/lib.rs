use localsavefile::{LocalSaveFileCommon, localsavefile, localsavefile_impl};
use savefile::prelude::Savefile;

#[localsavefile(version = 2, name = "settings")]
pub struct Settings {
    enabled: bool,
}

#[localsavefile_impl(path = "config")]
#[derive(Default, Savefile)]
pub struct Preferences {
    name: String,
}

pub fn version() -> u32 {
    Settings::get_version()
}
