#[macro_use]
extern crate prefixopt_derive;
extern crate clap;
extern crate prefixopt;

use prefixopt::{PrefixOpt, PrefixOptContainer};

#[derive(PrefixOpt)]
pub struct Settings {
    pub count: u32,
}

#[derive(PrefixOpt)]
pub enum SortOrder {
    Asc,
    Desc,
}

pub fn apply(settings: Settings, matches: &clap::ArgMatches) -> Option<Settings> {
    Settings::with_prefix("settings").override_arguments(settings, matches)
}
