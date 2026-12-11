use arch_network_config::OverrideArgs;

#[derive(OverrideArgs)]
#[default_config_path("/srv/example.toml")]
pub struct Options {
    #[required_non_empty]
    pub peer: String,
    pub port: Option<u16>,
    pub listen: bool,
}
