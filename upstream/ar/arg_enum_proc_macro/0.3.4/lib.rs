use arg_enum_proc_macro::ArgEnum;

#[derive(ArgEnum)]
pub enum Choice {
    Quick,
    /// Keeps the result stable.
    #[arg_enum(name = "steady", alias = "default")]
    Stable,
}

pub fn accepted() -> [&'static str; 3] {
    Choice::variants()
}
