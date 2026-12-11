#[derive(mr_env_macro::EnvConfig)]
pub struct Config {
    #[env(name = "PORT", default = "8000")]
    pub port: u16,
    #[env(name = "HOST", required = true)]
    pub host: String,
}
