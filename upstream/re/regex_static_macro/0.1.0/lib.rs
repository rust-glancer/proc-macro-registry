use regex_static::once_cell::sync::Lazy;
use regex_static::Regex;

pub static LAZY: Lazy<Regex> = regex_static::lazy_regex!("prefix");

pub fn static_pattern() -> &'static Regex {
    regex_static::static_regex!("prefix")
}

pub fn owned_pattern() -> Regex {
    regex_static::regex!("prefix")
}
