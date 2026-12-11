use auto_args::AutoArgs;

#[derive(AutoArgs)]
pub struct Flags<T> {
    pub verbose: bool,
    pub value: T,
}

#[derive(AutoArgs)]
pub struct Host(pub String);

#[derive(AutoArgs)]
pub struct Empty;

#[derive(AutoArgs)]
pub enum Mode {
    Fast,
    File { path: String },
}

pub fn flags() -> Result<Flags<String>, auto_args::Error> {
    Flags::parse_vec(vec!["--value=example".into()])
}
