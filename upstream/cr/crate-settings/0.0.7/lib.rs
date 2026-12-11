use crate_settings::settings;

pub struct Config;

impl Config {
    pub const DEFAULT_ENABLED: bool = true;
}

pub const ENABLED: bool = settings!("witness-crate-settings", "enabled", Config::DEFAULT_ENABLED);
