use clap::Parser;
use clap_duration::{
    assign_duration_range_validator, duration_range_validator, duration_range_value_parse,
};
use duration_human::{DurationHuman, DurationHumanValidator};

assign_duration_range_validator!(LIFETIME_RANGE = {default: 333s, min: 1min, max: 60day});

#[derive(Parser)]
pub struct Options {
    #[arg(
        long,
        default_value = LIFETIME_RANGE.default,
        value_parser = |value: &str| LIFETIME_RANGE.parse_and_validate(value)
    )]
    pub lifetime: DurationHuman,
    #[arg(
        long,
        default_value = "20min",
        value_parser = duration_range_value_parse!(min: 10min, max: 1h)
    )]
    pub interval: DurationHuman,
}

pub fn configured_range() -> DurationHumanValidator {
    duration_range_validator!(default: 5s, min: 1s, max: 30s)
}
