use derpscfg::prelude::*;
use std::str::FromStr;

#[derive(Derpscfg)]
pub struct Config {
    #[scfg(default = 8080)]
    pub port: u16,
    #[scfg(name = "site")]
    pub service_name: String,
}

#[derive(Derpscfg)]
pub struct Endpoint {
    #[scfg(param)]
    pub host: String,
    #[scfg(skip, default = false)]
    pub cached: bool,
}

#[derive(Derpscfg)]
pub enum Mode {
    FastMode,
    Safe,
}

#[derive(DerpscfgScalar)]
pub struct PortNumber(pub u16);

impl FromStr for PortNumber {
    type Err = std::num::ParseIntError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        value.parse().map(Self)
    }
}
