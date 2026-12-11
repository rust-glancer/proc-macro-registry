use optional_struct::OptionalStruct;

#[derive(OptionalStruct)]
#[optional_derive(Debug)]
#[opt_some_priority]
pub struct Config {
    pub delay: Option<u32>,
    pub path: String,
}

#[derive(OptionalStruct)]
#[optional_name = "Woof"]
pub struct Renamed {
    pub delay: Option<u32>,
    pub path: String,
    pub percentage: f32,
}

pub fn apply(config: &mut Config, options: OptionalConfig) {
    config.apply_options(options);
}

pub fn custom() -> Woof {
    Woof::empty()
}
