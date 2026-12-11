use conflaguration::{BorrowedSettings, ConfigCodegen, ConfigDisplay, Settings, Validate};

#[derive(Settings, ConfigDisplay, Validate)]
pub struct Database {
    #[setting(default = 5432)]
    pub port: u16,
}

#[derive(Settings, ConfigDisplay, Validate)]
#[settings(prefix = "APP")]
pub struct Config {
    #[setting(default = "secret", envs = "TOKEN", sensitive)]
    pub token: String,
    #[setting(nested, prefix = "DB")]
    pub database: Database,
}

#[derive(Settings, ConfigCodegen)]
#[settings(prefix = "APP")]
pub struct BuildConfig {
    #[setting(default)]
    pub enabled: bool,
    #[setting(default = 4096)]
    pub rows: u16,
}

#[derive(BorrowedSettings)]
pub struct Input<'a> {
    pub name: &'a str,
    pub port: u16,
}
