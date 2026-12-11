use derive_from_env_proc::FromEnv;

#[derive(FromEnv)]
#[from_env(prefix = "APP")]
pub struct Config {
    #[from_env(default = 8000)]
    pub port: u16,
}

pub fn loader() -> fn() -> Result<Config, derive_from_env::FromEnvError> {
    Config::from_env
}
