#[derive(Clone, Debug, bpaf::Bpaf, bpaf_kit::Cli)]
#[bpaf(options, generate(make_settings))]
#[cli(parser = make_settings, log = false)]
pub struct Settings {
    #[bpaf(long, switch)]
    pub debug: bool,
}

#[derive(Clone, Debug, bpaf::Bpaf, bpaf_kit::Cli)]
#[bpaf(options("demo"))]
#[cli(log = "info")]
pub struct CargoOptions {
    #[bpaf(external(bpaf_kit::log::log_args))]
    #[cli(log_args)]
    pub log: bpaf_kit::log::LogArgs,
}
