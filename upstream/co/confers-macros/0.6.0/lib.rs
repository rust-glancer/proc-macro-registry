use confers::{Config, ConfigClap, ConfigMigration, ConfigModules, ConfigSchema};

#[derive(
    Clone,
    Debug,
    serde::Deserialize,
    serde::Serialize,
    Config,
    ConfigClap,
    ConfigMigration,
    ConfigModules,
    ConfigSchema,
)]
#[config(version = 4)]
pub struct Options {
    #[config(default = 8080u16, name_clap_long = "port", module_group = "network")]
    pub port: u16,
}

pub fn schema() -> serde_json::Value {
    Options::json_schema()
}
