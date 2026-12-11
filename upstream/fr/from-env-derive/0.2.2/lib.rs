use from_env_derive::FromEnvDerive;

trait FromEnv {
    fn from_env(name: &str, value: Option<String>, fallback: Option<String>) -> Self;
}

impl FromEnv for u16 {
    fn from_env(_: &str, value: Option<String>, fallback: Option<String>) -> Self {
        value.or(fallback).unwrap().parse().unwrap()
    }
}

#[derive(FromEnvDerive)]
pub struct Config {
    #[env_var(SERVICE_PORT)]
    #[env_default("80")]
    pub port: u16,
}
