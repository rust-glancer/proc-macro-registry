#[cfg(test)]
mod tests {
    use structopt::StructOpt as Cli;

    const DEFAULT_HEX: &str = "a";

    fn parse_hex(value: &str) -> Result<u32, std::num::ParseIntError> {
        u32::from_str_radix(value, 16)
    }

    fn build_cache() -> u8 {
        1
    }

    #[derive(Cli)]
    pub struct Limits {
        #[structopt(long, parse(try_from_str = parse_hex), default_value = DEFAULT_HEX)]
        pub limit: u32,
        #[structopt(skip = build_cache())]
        pub cache: u8,
    }

    fn check_count(value: String) -> Result<(), String> {
        value
            .parse::<usize>()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    #[derive(Cli)]
    pub struct Command<T: structopt::StructOpt + 'static> {
        #[structopt(flatten)]
        pub args: T,
        #[structopt(long, default_value, validator(check_count))]
        pub jobs: usize,
    }

    #[derive(Cli)]
    pub enum Operation {
        Scan {
            #[structopt(flatten)]
            limits: Limits,
        },
        Close,
    }

    #[test]
    fn parses_custom_values_and_flattened_subcommands() {
        let matches = Limits::clap().get_matches_from(&["cli"]);
        let defaults = Limits::from_clap(&matches);
        assert_eq!(defaults.limit, 10);
        assert_eq!(defaults.cache, 1);

        let command = Command::<Limits>::from_iter_safe(["cli", "--jobs", "2"]).unwrap();
        assert_eq!(command.jobs, 2);
        assert_eq!(command.args.limit, 10);

        let operation = Operation::from_iter_safe(["cli", "scan", "--limit", "1a"]).unwrap();
        assert!(matches!(operation, Operation::Scan { limits } if limits.limit == 26));
        assert!(!<Limits as structopt::StructOptInternal>::is_subcommand());
        assert!(<Operation as structopt::StructOptInternal>::is_subcommand());
    }
}
