use arg::Args;

#[derive(Args)]
pub struct Command {
    #[arg(short, long = "count", default_value = "42", env_value)]
    pub count: u32,
    #[arg(required)]
    pub path: String,
}

pub fn parse(value: &str) -> Result<Command, arg::ParseKind<'_>> {
    Command::from_text(value)
}
