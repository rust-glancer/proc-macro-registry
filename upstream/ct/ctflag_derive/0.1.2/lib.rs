use ctflag::Flags;

#[derive(Flags)]
pub struct Config {
    #[flag(short = 'v', desc = "Print details")]
    pub verbose: bool,
    #[flag(default = 10, placeholder = "SECONDS")]
    pub timeout: u32,
}
