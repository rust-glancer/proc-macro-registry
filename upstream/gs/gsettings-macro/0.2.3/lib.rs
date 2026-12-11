use gsettings_macro::gen_settings;

#[gen_settings(file = "./schema.xml", id = "dev.witness.settings")]
pub struct AppSettings;

pub fn wrap() -> AppSettings {
    AppSettings::default()
}
