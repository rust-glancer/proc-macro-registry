use env_extract::{ConfigStruct, EnvVar};

#[derive(EnvVar)]
#[var_name = "APP_MODE"]
pub enum Mode {
    #[case(convert = "any")]
    Fast,
    #[default]
    Slow,
    #[ignore_variant]
    Other,
}

#[derive(ConfigStruct)]
pub struct Config {
    #[var_name = "APP_HOST"]
    #[default("localhost")]
    pub host: String,
    #[default("8080")]
    pub port: u16,
    pub tls: bool,
    #[enumerated]
    pub mode: Mode,
}

pub fn load() -> (Config, Mode) {
    (Config::get(), Mode::get())
}
