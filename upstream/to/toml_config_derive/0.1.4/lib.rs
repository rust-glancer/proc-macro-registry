use serde::{Deserialize, Serialize};
use toml_config_trait::{TomlConfig, TomlConfigTrait};

#[derive(Default, Deserialize, Serialize, TomlConfig)]
pub struct Settings {
    pub port: u16,
}

pub fn check() -> Settings {
    Settings::new_default_config()
}
