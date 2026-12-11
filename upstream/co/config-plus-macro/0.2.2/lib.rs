use config_plus::Configuration;
use serde::Deserialize;

#[derive(Deserialize, Configuration)]
#[config(
    prefix = "service",
    file(path = "settings.toml", require = true),
    environment = false
)]
pub struct Settings {
    pub port: u16,
}

pub fn check() -> &'static Settings {
    Settings::config()
}
