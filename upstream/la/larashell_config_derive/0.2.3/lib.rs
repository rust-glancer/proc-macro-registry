#[derive(Default, larashell_config_derive::ConfigDeserialize)]
pub struct Config {
    #[config(alias = "NAME")]
    pub name: String,
    #[config(skip)]
    pub debug: bool,
}

#[derive(serde::Deserialize, larashell_config_derive::SerdeReplace)]
pub struct Port(pub u16);
