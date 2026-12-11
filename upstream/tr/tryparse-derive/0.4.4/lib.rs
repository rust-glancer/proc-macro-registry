#[derive(serde::Deserialize, tryparse_derive::LlmDeserialize)]
pub struct Entry {
    pub title: String,
    pub repetitions: u16,
}

#[derive(serde::Deserialize, tryparse_derive::LlmDeserialize)]
pub enum Selection {
    Active,
    Paused,
}

pub fn entry(input: &str) -> tryparse::error::Result<Entry> {
    tryparse::parse_llm(input)
}
