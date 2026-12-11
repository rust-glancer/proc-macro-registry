fn run(_: &Vec<CLIFlagType>) {}

cli_builder_macros::cli_builder! {
    default = run;
    commands = [CLICommand {
        short_keyword: None,
        keyword: "run",
        description: "Run the sample command.",
        command: run,
    }];
    flags = [CLIFlag {
        short_flag: "q",
        long_flag: "quiet",
        description: "Reduce output.",
        argument_name: None,
    }];
}

pub fn runtime() -> cli::Runtime {
    cli::Runtime::new()
}
