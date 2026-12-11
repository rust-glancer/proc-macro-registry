use literal_enum::LiteralEnum;

#[derive(LiteralEnum)]
pub enum Command {
    Up,
    #[lit = "go-down"]
    Down,
    Reset,
}

#[derive(LiteralEnum)]
pub enum Switch {
    #[lit = true]
    Enabled,
    #[lit = false]
    Disabled,
}

pub fn parse(value: &str) -> Result<Command, &str> {
    Command::try_from(value)
}

pub fn encode(value: Switch) -> bool {
    value.into()
}
