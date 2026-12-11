use spdlog::formatter::{pattern, runtime_pattern, Formatter, PatternFormatter, RuntimePattern};

pub fn static_formatter() -> impl Formatter {
    PatternFormatter::new(pattern!("{payload}"))
}

pub fn runtime_formatter(input: &str) -> spdlog::Result<RuntimePattern> {
    runtime_pattern!(input)
}
