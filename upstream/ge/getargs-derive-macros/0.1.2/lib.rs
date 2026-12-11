use getargs_derive::{GetArgs, ValueEnum};

#[derive(ValueEnum)]
pub enum Mode {
    #[value(name = "safe", alias = "s")]
    Safe,
    #[value(name = "fast")]
    Fast,
}

#[derive(GetArgs)]
pub struct Options {
    #[arg(long = "verbose")]
    pub verbose: bool,
}

pub fn parse() -> Result<Options, getargs_derive::Error<'static>> {
    Options::from_args(["--verbose"].into_iter())
}
