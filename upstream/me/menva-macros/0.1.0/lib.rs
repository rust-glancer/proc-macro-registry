use menva::FromEnv;

#[derive(FromEnv)]
pub struct Settings {
    #[env_prefix("APP_")]
    pub max_items: u32,
    pub active: bool,
}

pub fn specified() -> Settings {
    Settings::from_env_with_prefix("CLI_")
}

pub fn configured() -> Settings {
    Settings::from_env()
}
