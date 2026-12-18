/// Launch or stop a task.
#[derive(argp::FromArgs)]
pub struct Cli {
    #[argp(subcommand)]
    pub action: Action,
}

#[derive(argp::FromArgs)]
#[argp(subcommand)]
pub enum Action {
    Run(Run),
    Stop(Stop),
    #[argp(dynamic)]
    Extra(Plugins),
}

/// Launch a task.
#[derive(argp::FromArgs)]
#[argp(subcommand, name = "run")]
pub struct Run {
    /// Number of attempts.
    #[argp(option, short = 'n', from_str_fn(parse_number), default = "1")]
    pub count: u32,
}

/// Stop a task.
#[derive(argp::FromArgs)]
#[argp(subcommand, name = "stop")]
pub struct Stop {}

fn parse_number(value: &str) -> Result<u32, String> {
    value.parse::<u32>().map_err(|error| error.to_string())
}

pub struct Plugins;

impl argp::DynamicSubCommand for Plugins {
    fn commands() -> &'static [&'static argp::CommandInfo] {
        &[]
    }

    fn try_from_args(_: &[&str], _: &[&std::ffi::OsStr]) -> Option<Result<Self, argp::EarlyExit>> {
        None
    }
}

pub fn plugin_commands() -> &'static [&'static argp::CommandInfo] {
    <Action as argp::SubCommands>::dynamic_commands()
}
