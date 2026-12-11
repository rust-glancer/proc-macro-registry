use derive_config::{DeriveJsonConfig, DeriveTomlConfig, DeriveYamlConfig};

#[derive(serde::Serialize, serde::Deserialize, DeriveJsonConfig)]
pub struct JsonConfig {
    pub port: u16,
}

#[derive(serde::Serialize, serde::Deserialize, DeriveTomlConfig)]
pub struct TomlConfig {
    pub port: u16,
}

#[derive(serde::Serialize, serde::Deserialize, DeriveYamlConfig)]
pub struct YamlConfig {
    pub port: u16,
}
