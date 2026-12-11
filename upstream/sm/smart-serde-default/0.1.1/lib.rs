use serde::Deserialize;
use smart_default::SmartDefault;
use smart_serde_default::smart_serde_default;

const DEFAULT_PORT: u16 = 8080;

#[smart_serde_default]
#[derive(Deserialize, SmartDefault)]
pub struct Config {
    #[smart_default(DEFAULT_PORT)]
    pub port: u16,
}

pub fn defaults() -> (u16, u16) {
    let from_rust = Config::default();
    let from_serde: Config = serde_json::from_str("{}").expect("default configuration");
    (from_rust.port, from_serde.port)
}
