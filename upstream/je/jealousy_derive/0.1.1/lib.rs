use jealousy::FromEnv;

#[derive(FromEnv, serde::Serialize, serde::Deserialize)]
#[from_env(prefix = "APP_")]
pub struct Config {
    pub port: u16,
}

pub const PREFIX: &str = Config::PREFIX;
