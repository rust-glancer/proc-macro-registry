use serde_env_field::EnvField;

#[serde_env_field_wrap::env_field_wrap]
pub struct Config {
    pub count: u32,
    pub names: Vec<String>,
    #[env_field_wrap(skip)]
    pub raw: String,
}

#[serde_env_field_wrap::env_field_wrap]
pub enum Mode {
    #[env_field_wrap(skip)]
    Plain(String),
    Count(u32),
}

pub fn verify(config: Config) {
    let _: EnvField<u32> = config.count;
    let _: Vec<EnvField<String>> = config.names;
    let _: String = config.raw;
    let _: fn(EnvField<u32>) -> Mode = Mode::Count;
    let _: fn(String) -> Mode = Mode::Plain;
}
