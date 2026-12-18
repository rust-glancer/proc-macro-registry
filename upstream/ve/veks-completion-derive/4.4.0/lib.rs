#[derive(veks_completion_derive::VeksCli)]
pub struct Cli {
    #[arg(long)]
    pub limit: Option<u32>,
}
