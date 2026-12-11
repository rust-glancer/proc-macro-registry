#[cfg(not(debug_assertions))]
use std::env;
use std::fmt::Formatter;

use net_config::NetConfig;
use serde::{Deserialize, Serialize};
use toml::to_string;

#[derive(NetConfig, Serialize, Deserialize)]
pub struct Settings {
    pub port: u16,
}

pub fn configuration(path: &str) -> Result<Settings, config::ConfigError> {
    Settings::new(path).build()
}
