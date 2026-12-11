use blarg::derive::{BlargChoices, BlargParser, BlargSubParser};
use blarg::{Choices, CommandLineParser, Optional, Parameter, SubCommand, Switch};

#[derive(Default, BlargParser)]
#[blarg(program = "app", initializer = init, hints_off)]
pub struct Cli {
    #[blarg(short = 'v')]
    pub verbose: bool,
}

impl Cli {
    fn init() -> Self {
        Self::default()
    }
}

#[derive(Default, BlargSubParser)]
#[blarg(about = "Show results", hints_off)]
pub struct Show {
    pub limit: Option<u16>,
}

#[derive(BlargChoices, Clone, Copy)]
pub enum Mode {
    #[blarg(help = "Quick mode")]
    Quick,
    #[blarg(hidden)]
    Internal,
    Full,
}
