#[derive(clip_derive::FromStr)]
pub enum Style {
    Short,
    Informal,
}

#[derive(clip_derive::TryParse, clip_derive::AsArg)]
pub struct Args {
    pub label: String,
    pub count: u32,
}

#[derive(clip_derive::AsCommand)]
pub enum Command {
    Add,
    Remove,
}
