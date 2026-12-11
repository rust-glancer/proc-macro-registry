use lazy_settings::settings;

#[settings(key = "service")]
pub struct Settings {
    pub port: u16,
}

pub fn check(instance: &str) -> Result<Settings, lazy_settings::eyre::Report> {
    Settings::get(instance)
}
