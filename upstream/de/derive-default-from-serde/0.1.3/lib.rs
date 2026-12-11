use derive_default_from_serde::SerdeDefault;

#[derive(serde::Deserialize, SerdeDefault)]
pub struct Config {
    #[serde(default)]
    pub enabled: bool,
}

pub fn defaults() -> Config {
    Config::default()
}
