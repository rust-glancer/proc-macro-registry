use usage_rs::{ArgGroup, Args, Cli, Config, Subcommands, ValueEnum};

#[derive(ValueEnum)]
pub enum Syntax {
    #[usage(name = "json", alias = "j")]
    Json,
    #[usage(name = "yaml")]
    Yaml,
}

#[derive(ArgGroup)]
#[usage(name = "format")]
pub enum Format {
    Plain,
    Pretty,
}

#[derive(Args)]
pub struct Print {
    #[usage(long, value_enum)]
    pub syntax: Option<Syntax>,
}

#[derive(Subcommands)]
pub enum Command {
    Print(Print),
    Version,
}

#[derive(Cli)]
#[usage(bin = "docs")]
pub struct App {
    #[usage(arg_group)]
    pub format: Option<Format>,
    #[usage(subcommand)]
    pub command: Option<Command>,
}

#[derive(Config)]
pub struct Settings {
    #[usage(env = "DOCS_JOBS", default = 4)]
    pub jobs: u64,
}

pub fn metadata() -> (String, String) {
    (App::to_kdl(), Settings::spec_kdl())
}

pub fn parse<'v>(args: &[&'v std::ffi::OsStr]) -> Result<App, usage_rs::Error<'static, 'v>> {
    App::parse_from(args)
}
