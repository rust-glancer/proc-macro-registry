use defaulted::Defaulted;

#[derive(Defaulted)]
#[defaulted(Default)]
pub struct Options {
    #[defaulted(default = 443)]
    pub port: u16,
    pub label: String,
    #[defaulted(ignore)]
    pub verbose: bool,
}

#[derive(Defaulted)]
pub enum Mode {
    #[defaulted]
    Normal,
    Strict,
}

pub fn verify(option: &Options) -> bool {
    option.is_defaulted()
}
