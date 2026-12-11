fn default_port() -> u16 {
    8080
}

#[twelf::config]
#[derive(Debug)]
pub struct Options {
    #[serde(default = "default_port")]
    pub port: u16,
}

pub fn load() -> Result<Options, twelf::Error> {
    Options::with_layers(&[twelf::Layer::Env(Some("EXAMPLE_".into()))])
}
