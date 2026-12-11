use apollo_configuration::{ErrorCollector, Validate, configuration};

#[configuration]
pub struct Config {
    pub enabled: bool,
    pub value: u32,
}

#[configuration(validate = validate)]
pub struct Other {
    pub value: u32,
}

fn validate(_: &Other, _: ErrorCollector<'_>) {}

#[configuration]
pub enum Mode {
    Fast,
    #[config(default)]
    Safe,
}

pub fn default_mode() -> Mode {
    Mode::default()
}
