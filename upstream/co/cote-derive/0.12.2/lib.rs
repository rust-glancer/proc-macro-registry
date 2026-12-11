use cote::prelude::*;

#[derive(Cote)]
pub struct Settings {
    #[arg(value = 2, alias = "-d")]
    pub depth: u32,
}

#[derive(CoteOpt, CoteVal)]
#[coteval(igcase)]
pub enum Display {
    Text,
    Json,
}

pub fn read_settings(args: Args) -> cote::Result<Settings> {
    Settings::parse(args)
}
