use serde::Deserialize;
use structopt::StructOpt;
use structopt_toml::StructOptToml;

#[derive(StructOpt, StructOptToml, Deserialize)]
pub struct Network {
    #[structopt(long, name = "listen-port", default_value = "8080")]
    pub port: u16,
}

#[derive(StructOpt, StructOptToml, Deserialize)]
pub struct Settings {
    #[structopt(flatten)]
    pub network: Network,
}
