use toml_spanner::Toml;

const fn default_port() -> u16 {
    8080
}

#[derive(Toml)]
#[toml(Toml)]
pub struct Config {
    #[toml(default = default_port())]
    pub port: u16,
}

#[derive(Toml)]
#[toml(ToToml)]
pub struct Address(pub String);

pub fn read(input: &str) -> Result<Config, toml_spanner::FromTomlError> {
    toml_spanner::from_str(input)
}

pub fn write(config: &Config) -> Result<String, toml_spanner::ToTomlError> {
    toml_spanner::to_string(config)
}

pub fn address_value(
    addr: Address,
    arena: &toml_spanner::Arena,
) -> Result<(), toml_spanner::ToTomlError> {
    use toml_spanner::ToToml;
    let _ = addr.to_toml(arena)?;
    Ok(())
}
