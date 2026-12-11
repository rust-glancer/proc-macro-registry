use confique::Config;
use rust_config_tree::{ConfigOverrides, ConfigSchema};
use std::path::PathBuf;

#[derive(ConfigOverrides)]
pub struct Cli {
    #[config_override(path = "server.port")]
    pub port: Option<u16>,
    #[config_override("server.active")]
    pub active: bool,
}

#[derive(Config, ConfigSchema)]
pub struct Settings {
    #[config(default = [])]
    pub include: Vec<PathBuf>,
}
