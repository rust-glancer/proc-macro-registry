use config_parser2::{ConfigParse, ConfigParser, Result};

#[derive(ConfigParse, Default)]
pub struct Options {
    pub name: String,
    pub headers: Vec<String>,
    pub security: Security,
}

#[derive(ConfigParse, Default)]
pub struct Security {
    pub secure: bool,
}

pub fn parse(source: &str) -> Result<Options> {
    let mut options = Options::default();
    options.parse(source.parse::<toml::Value>()?)?;
    Ok(options)
}
