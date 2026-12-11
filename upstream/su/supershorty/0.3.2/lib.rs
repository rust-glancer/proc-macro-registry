#[derive(supershorty::Args)]
#[args(name = "example", allow_no_args = true)]
pub struct Options {
    #[arg(flag = 'r', help = "Repeat count")]
    pub repeats: Option<u64>,
    #[arg(flag = 'v', help = "Print extra detail")]
    pub verbose: bool,
    #[arg(flag = 't')]
    pub text: Option<Box<str>>,
}

pub fn parse() -> Result<Options, std::process::ExitCode> {
    Options::parse()
}
