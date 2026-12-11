use pound::{ArgValue, FromArg, Parse, ValueEnum};

const BUILD: &str = "1.0";

fn parse_value(raw: &str) -> Result<u8, std::num::ParseIntError> {
    raw.parse()
}

fn check(value: &u8) -> Result<(), &'static str> {
    if *value > 0 {
        Ok(())
    } else {
        Err("zero")
    }
}

#[derive(Parse)]
#[pound(version = BUILD)]
pub struct Options {
    #[pound(long, parse = parse_value, validate = check)]
    value: u8,
    #[pound(long, default = "json")]
    format: Format,
}

#[derive(Parse)]
pub enum Command {
    #[pound(flatten)]
    Group(Commands),
    #[pound(alias = "go")]
    Run {
        #[pound(short)]
        fast: bool,
    },
}

#[derive(Parse)]
pub enum Commands {
    List,
}

#[derive(ValueEnum)]
#[pound(ignore_case)]
pub enum Format {
    Json,
    #[pound(name = "yml", alias = "yaml")]
    Yaml,
}

pub fn signatures() -> (&'static pound::CommandSpec, &'static [Format]) {
    let _ = Format::from_arg("JSON");
    (Options::SPEC, Format::ALL)
}
