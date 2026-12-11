use std::collections::HashMap;

use envconfig::Envconfig;

#[derive(Envconfig)]
pub struct Credentials {
    #[envconfig(from = "USERNAME")]
    pub username: Option<String>,
}

#[derive(Envconfig)]
pub struct Settings {
    #[envconfig(from = "PORT", default = "8080")]
    pub port: u16,
    #[envconfig(nested)]
    pub login: Credentials,
}

pub fn settings(values: &HashMap<String, String>) -> Result<Settings, envconfig::Error> {
    Settings::init_from_hashmap(values)
}
