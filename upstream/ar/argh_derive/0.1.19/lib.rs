#[cfg(test)]
mod tests {
    use argh::{
        ArgsInfo as Metadata, CommandInfoWithArgs, FromArgValue as Choice, FromArgs as Cli,
        SubCommandInfo,
    };

    const DEFAULT: u32 = 10;

    fn parse(value: &str) -> Result<u32, String> {
        value.parse::<u32>().map_err(|err| err.to_string())
    }

    #[derive(Choice, PartialEq, Debug)]
    enum Mode {
        PlainText,
        #[argh(name = "js")]
        Json,
    }

    /// Input limits.
    #[derive(Cli, Metadata)]
    #[argh(help_triggers("-h", "--help"))]
    struct Limits {
        /// print logs
        #[argh(switch, usage)]
        verbose: bool,
        /// input limit
        #[argh(
            option,
            short = 'l',
            long = "max-count",
            hidden_help,
            from_str_fn(parse),
            default = "DEFAULT"
        )]
        limit: u32,
        /// remaining inputs
        #[argh(positional, greedy)]
        paths: Vec<String>,
    }

    #[derive(Cli, Metadata)]
    #[argh(subcommand, name = "run", description = "Run the command.")]
    struct Run {}

    #[derive(Cli, Metadata)]
    #[argh(subcommand)]
    enum Action {
        Run(Run),
        #[argh(dynamic)]
        Other(DynamicAction),
    }

    struct DynamicAction;

    impl argh::DynamicSubCommand for DynamicAction {
        fn commands() -> &'static [&'static argh::CommandInfo] {
            &[&argh::CommandInfo {
                name: "other",
                description: "Other command.",
                short: &'\0',
            }]
        }

        fn try_redact_arg_values(
            name: &[&str],
            _args: &[&str],
        ) -> Option<Result<Vec<String>, argh::EarlyExit>> {
            (name.last() == Some(&"other")).then(|| Ok(vec![]))
        }

        fn try_from_args(name: &[&str], _args: &[&str]) -> Option<Result<Self, argh::EarlyExit>> {
            (name.last() == Some(&"other")).then(|| Ok(Self))
        }
    }

    #[test]
    fn parses_choices_defaults_and_subcommands() {
        assert_eq!(Mode::from_arg_value("plain_text").unwrap(), Mode::PlainText);
        assert_eq!(Mode::from_arg_value("js").unwrap(), Mode::Json);
        assert!(Limits::from_args(&["cli"], &["--verbose"]).unwrap().verbose);
        assert_eq!(Limits::from_args(&["cli"], &[]).unwrap().limit, DEFAULT);
        assert_eq!(
            Limits::from_args(&["cli"], &["--max-count", "3"])
                .unwrap()
                .limit,
            3
        );

        assert_eq!(
            Limits::from_args(&["cli"], &["-l", "3", "first", "--rest"])
                .unwrap()
                .paths,
            ["first", "--rest"]
        );

        assert!(matches!(
            Action::from_args(&["cli", "run"], &[]),
            Ok(Action::Run(_))
        ));
        assert!(matches!(
            Action::from_args(&["cli", "other"], &[]),
            Ok(Action::Other(_))
        ));
        assert_eq!(<Action as argh::SubCommands>::COMMANDS[0].name, "run");
        assert_eq!(
            <Action as argh::SubCommands>::dynamic_commands()[0].name,
            "other"
        );
        assert_eq!(Action::get_args_info().commands.len(), 2);
    }
}
