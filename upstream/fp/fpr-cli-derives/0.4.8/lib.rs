use fpr_cli::{
    select_line, Actions, Acts, Arg, Args, ErrActs, ErrArgs, Init, MyErr, Parse2, ParseCtx,
    ParsedArgs,
};

pub struct C {
    default_count: u32,
}

#[derive(fpr_cli::Args)]
#[args(desc = "Show options", f = run_show, pos = "Optional words")]
pub struct Show {
    #[arg(desc = "Number of rows", d = default_count)]
    count: u32,
    #[arg(desc = "Number of columns", s = (3u32))]
    columns: u32,
}

fn default_count(c: &C) -> u32 {
    c.default_count
}

fn run_show(_context: &C, arguments: Show, words: Vec<&str>) -> Result<(), String> {
    let _ = (arguments.count, arguments.columns, words);
    Ok(())
}

#[derive(fpr_cli::Acts)]
#[acts(desc = "Available commands")]
pub struct Commands(Show);

#[derive(fpr_cli::Actions, Clone)]
pub enum Mode {
    ReadOnly,
    ReadWrite,
}
