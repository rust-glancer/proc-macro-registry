use multicast::{Args, Env, Options};
use serde::Deserialize;

#[derive(Deserialize, Args)]
pub struct Positional {
    pub name: String,
}

#[derive(Deserialize, Options)]
pub struct Flags {
    pub verbose: bool,
    #[multicast(count, alias = "q")]
    pub quiet: u32,
}

#[derive(Deserialize, Env)]
pub struct Environment {
    #[multicast(env = "PORT", default = 80)]
    pub port: u16,
    pub log_level: Option<String>,
}
