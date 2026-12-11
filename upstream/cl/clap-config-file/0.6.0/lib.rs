use clap_config_file::ClapConfigFile;

#[derive(ClapConfigFile)]
#[config_file_name = "demo"]
#[config_file_formats = "yaml,toml"]
pub struct Settings {
    #[config_arg(name = "server-port", short = 'p', default_value = "8080")]
    pub port: u16,
    #[config_arg(accept_from = "config_only")]
    pub database_url: Option<String>,
    #[config_arg(multi_value_behavior = "overwrite")]
    pub paths: Vec<String>,
    #[config_arg(positional)]
    pub target: Option<String>,
    pub internal: bool,
}
