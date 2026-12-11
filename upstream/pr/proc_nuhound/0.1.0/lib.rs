use nuhound::{Report, ResultExtension};
use proc_nuhound::{convert, custom, examine};

pub fn parse(text: &str) -> Report<u32> {
    convert!(text.parse::<u32>(), "could not parse {}", text)
}

pub fn read(text: &str) -> Report<u32> {
    if text.is_empty() {
        return custom!("empty input");
    }
    examine!(parse(text), "input error")
}
