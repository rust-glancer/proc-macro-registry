fn parse(s: &str) -> Result<u32, std::num::ParseIntError> {
    s.parse()
}

#[derive(clap::Parser)]
pub struct Options {
    #[arg(value_parser = parse)]
    count: u32,
}

#[cfg(test)]
mod tests {
    use clap::{Parser, ValueEnum as CliValue};

    const JSON_NAME: &str = "json-v2";
    const JSON_ALIASES: [&str; 2] = ["json", "machine"];
    const HIDE_JSON: bool = true;

    fn json_help() -> &'static str {
        "Write JSON."
    }

    #[derive(Clone, Debug, PartialEq, Eq, CliValue)]
    #[repr(u8)]
    #[value(rename_all = "snake_case")]
    enum Output {
        PlainText = 1,
        #[value(name = JSON_NAME, help = json_help(), alias("js"), aliases(JSON_ALIASES), hide = HIDE_JSON)]
        Json = 2,
        #[cfg_attr(all(), value(skip))]
        Internal(u8) = 3,
        #[cfg(any())]
        Disabled(u8) = 4,
    }

    #[derive(Parser)]
    struct CommandLine {
        #[arg(value_enum)]
        output: Output,
    }

    #[test]
    fn value_enum_supplies_the_variants_and_parser_values() {
        assert_eq!(Output::value_variants(), &[Output::PlainText, Output::Json]);
        assert_eq!(
            Output::PlainText.to_possible_value().unwrap().get_name(),
            "plain_text"
        );
        let json = Output::Json.to_possible_value().unwrap();
        assert_eq!(json.get_name(), JSON_NAME);
        assert_eq!(json.get_help().unwrap().to_string(), json_help());
        assert!(json.is_hide_set());
        assert!(Output::Internal(0).to_possible_value().is_none());
        assert_eq!(
            CommandLine::try_parse_from(["program", "js"])
                .unwrap()
                .output,
            Output::Json
        );
        assert_eq!(
            CommandLine::try_parse_from(["program", "machine"])
                .unwrap()
                .output,
            Output::Json
        );
    }

    #[derive(Clone, Debug, PartialEq, Eq, CliValue)]
    enum LegacyOutput {
        #[clap(name("display"))]
        PlainText,
        #[clap(skip)]
        Internal {},
    }

    #[test]
    fn legacy_helpers_still_name_and_skip_variants() {
        assert_eq!(LegacyOutput::value_variants(), &[LegacyOutput::PlainText]);
        assert_eq!(
            LegacyOutput::PlainText
                .to_possible_value()
                .unwrap()
                .get_name(),
            "display"
        );
        assert!(LegacyOutput::Internal {}.to_possible_value().is_none());
    }
}

#[cfg(test)]
mod commands {
    use clap::{Args, FromArgMatches, Parser, Subcommand as Commands};

    const GROUP: &str = "limits";
    const RESET: &str = "reset";
    const DEFAULT: u32 = 10;

    #[derive(Args)]
    #[group(id = GROUP)]
    struct Limits {
        #[arg(long, value_parser = super::parse, default_value_t = DEFAULT, action = clap::ArgAction::Set)]
        limit: u32,
    }

    #[derive(Args)]
    #[group(skip)]
    struct Empty;

    #[derive(Commands)]
    enum More {
        Show,
    }

    #[derive(Commands)]
    enum Operation {
        #[command(name = RESET, visible_alias("clear"))]
        Reset {
            #[arg(value_parser = super::parse)]
            level: u32,
        },
        #[command(flatten)]
        More(More),
    }

    #[derive(Parser)]
    struct Cli {
        #[command(flatten)]
        limits: Limits,
        #[command(subcommand)]
        operation: Operation,
    }

    #[test]
    fn args_and_subcommand_traits() {
        assert_eq!(Limits::group_id(), Some(clap::Id::from(GROUP)));
        assert!(Empty::group_id().is_none());
        let matches = Limits::augment_args(clap::Command::new("cli")).get_matches_from(["cli"]);
        assert_eq!(Limits::from_arg_matches(&matches).unwrap().limit, DEFAULT);
        assert!(Operation::has_subcommand(RESET));
        assert!(Operation::has_subcommand("show"));
        let cli = Cli::try_parse_from(["cli", "clear", "3"]).unwrap();
        assert_eq!(cli.limits.limit, DEFAULT);
        assert!(matches!(cli.operation, Operation::Reset { level: 3 }));
    }
}

#[cfg(test)]
mod parser_forms {
    use clap::{Args, CommandFactory, FromArgMatches, Parser, Subcommand};

    #[derive(Parser)]
    struct Empty;

    #[derive(Parser)]
    enum TopLevel {
        Run { count: u32 },
    }

    #[test]
    fn parser_selects_the_matching_trait_family() {
        let _ = <Empty as CommandFactory>::command();
        let _ = <Empty as Args>::group_id();
        assert!(<TopLevel as Subcommand>::has_subcommand("run"));
        let matches = <TopLevel as CommandFactory>::command().get_matches_from(["top", "run", "3"]);
        let parsed = <TopLevel as FromArgMatches>::from_arg_matches(&matches).unwrap();
        assert!(matches!(parsed, TopLevel::Run { count: 3 }));
    }
}

#[derive(clap::Parser)]
pub struct LegacyOptions {
    #[clap(value_parser(parse))]
    count: u32,
}

const CLI_NAME: &str = "batch";
const BATCH_FLAG: &str = "batch-size";

fn batch_help() -> &'static str {
    "Number of rows in one batch"
}

#[derive(clap::Parser)]
#[command(name = CLI_NAME, author, version, about, long_about = None)]
pub struct Batches {
    #[clap(short = 'b', long = BATCH_FLAG, num_args = 0.., help = batch_help(), value_parser(parse))]
    sizes: Vec<u32>,
    #[arg(skip = Vec::new())]
    pending: Vec<u32>,
}

#[test]
fn flag_and_parser_work_together() {
    use clap::Parser;

    let cli = Batches::try_parse_from([CLI_NAME, "-b", "8", "32"]).unwrap();
    assert_eq!(cli.sizes, [8, 32]);
    assert!(cli.pending.is_empty());
}

#[derive(clap::Args)]
pub struct Reuse {
    #[arg(long, conflicts_with = "build", requires = "archive", value_name = "DIR")]
    pub extract_to: Option<std::path::PathBuf>,
    #[arg(long, groups(["input"]), conflicts_with_all = ["build"], requires_all(["manifest"]))]
    pub archive: Option<std::path::PathBuf>,
    #[arg(long)]
    pub build: bool,
    #[arg(long)]
    pub manifest: Option<std::path::PathBuf>,
}
