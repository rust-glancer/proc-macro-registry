#[derive(Debug)]
#[cli_settings_derive::cli_settings]
#[cli_settings_file = "#[derive(serde::Deserialize)]"]
#[cli_settings_clap = "#[derive(clap::Parser)]"]
pub struct Settings {
    #[cli_settings_file]
    #[cli_settings_clap = "#[arg(long)]"]
    pub port: u16,
    #[cli_settings_file]
    #[cli_settings_default = "3"]
    pub retries: u8,
}

pub fn build() -> anyhow::Result<Settings> {
    Settings::build(std::iter::empty(), ["app", "--port", "8080"])
}
