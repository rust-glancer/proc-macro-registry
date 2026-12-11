use serde::{Deserialize, Serialize};
use tola_config::{Config, FieldPath};

#[derive(Config, Default, Deserialize, Serialize)]
#[config(section = "server")]
pub struct Options {
    #[serde(rename = "port-number")]
    pub port: u16,
    pub active: Option<bool>,
}

pub const PORT: FieldPath = Options::FIELDS.port;
