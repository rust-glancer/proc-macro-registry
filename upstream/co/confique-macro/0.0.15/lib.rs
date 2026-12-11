use confique::Config;

#[derive(Config)]
pub struct Database {
    pub name: String,
}

#[derive(Config)]
#[config(layer_name = ReadySettings)]
pub struct Settings {
    #[config(nested)]
    pub nested: Database,
    #[config(env = "PORT", default = 8080)]
    pub port: u16,
}

pub fn partial(port: u16) -> Result<ReadySettings, confique::Error> {
    confique::layer!(Settings { port: #(port) })
}

pub fn validate_port(port: &u16) -> Result<(), confique::Error> {
    ReadySettings::validate_port(port)
}

pub fn complete() -> Result<Settings, confique::Error> {
    confique::config!(Settings { nested: { name: "main" } })
}
