#[blvm_sdk_macros::command(name = "show")]
pub struct Cli;

#[blvm_sdk_macros::module_config(name = "node")]
#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Settings {
    #[config_env("BLVM_PORT")]
    pub port: u16,
}

#[blvm_sdk_macros::blvm_module(config = Settings)]
pub struct Node {
    pub config: Settings,
}

#[blvm_sdk_macros::migration(version = 1)]
pub fn initial() {}

pub fn names() -> (&'static str, &'static str) {
    (Cli::CLI_NAME, Settings::CONFIG_SECTION_NAME)
}
