#[derive(Clone, Default, serde::Deserialize, provcfg::Configurable)]
pub struct Child {
    pub enabled: bool,
}

#[derive(Clone, Default, serde::Deserialize, provcfg::Configurable)]
pub struct Config {
    #[configurable(rename = "server-port")]
    pub port: u16,
    #[configurable(nested)]
    pub child: Child,
    #[configurable(skip)]
    pub cache: String,
}
