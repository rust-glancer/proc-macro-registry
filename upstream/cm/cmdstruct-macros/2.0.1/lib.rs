use cmdstruct::Command;

#[derive(Command)]
#[command(executable = "printer")]
pub struct Print {
    #[arg]
    pub file: String,
    #[arg(option = "--copies")]
    pub copies: Option<u32>,
    #[arg(flag = "--color")]
    pub color: bool,
}

#[derive(Command)]
#[command(executable_fn = program)]
pub struct Select {
    pub verbose: bool,
}

fn program(value: &Select) -> &'static str {
    if value.verbose {
        "printer-verbose"
    } else {
        "printer"
    }
}

pub fn witness(file: Print, select: Select) -> (std::process::Command, std::process::Command) {
    (file.command(), select.command())
}
