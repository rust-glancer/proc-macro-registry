use strategy_pattern_rs::{strategy_pattern_fn, strategy_pattern_type};

#[strategy_pattern_type]
pub struct TextStrategy(fn(String) -> String);

#[strategy_pattern_fn(strategy = TextStrategy, key = "upper")]
pub fn upper(input: String) -> String {
    input.to_uppercase()
}
