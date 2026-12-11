use mg_settings::{CompletionValues, EnumFromStr};

#[derive(mg_settings_macros::Setting)]
pub enum Mode {
    #[default]
    Normal,
    Wide,
}

#[derive(mg_settings_macros::Commands)]
pub enum Command {
    Quit,
    #[help(text = "Open a path.")]
    Open(String),
}

mod config {
    use mg_settings::settings::Settings;

    #[derive(mg_settings_macros::Settings)]
    pub struct Config {
        pub enabled: bool,
    }

    pub fn enabled() -> Config {
        let mut config = Config { enabled: false };
        config.set_value(ConfigVariant::Enabled(true));
        config
    }
}

pub use config::{enabled, Config};

pub fn parse_open(path: &str) -> Result<Command, String> {
    Command::create("open", path, None)
}

pub fn parse_mode() -> Mode {
    Mode::default()
}
