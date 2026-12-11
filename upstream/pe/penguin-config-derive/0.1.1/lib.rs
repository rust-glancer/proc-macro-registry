use penguin_config::prelude::*;

#[derive(Default, Serialize, Deserialize, PenguinConfigFile, PenguinConfigGenerate)]
#[penguin_config(path = "settings.json")]
pub struct Settings {
    pub enabled: bool,
}

pub fn read() -> Settings {
    Settings::read_config()
}

pub fn generate() {
    Settings::generate_penguin_config_file();
}
