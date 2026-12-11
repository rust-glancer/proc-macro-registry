use quickfig::core::{Config, Field, config_types::JSON};
use quickfig::derive::ConfigFields;

#[derive(ConfigFields)]
pub enum Settings {
    #[keys("database.url", "database.port")]
    Database,
    Logging,
}

pub fn lookup(config: &Config<JSON>) -> Option<Vec<Field<'_, JSON>>> {
    config.get(Settings::Database)
}
