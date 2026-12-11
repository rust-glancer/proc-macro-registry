#[derive(veil::Redact)]
#[redact(all)]
pub struct Record {
    #[redact(skip)]
    pub label: String,
    #[redact(partial)]
    pub token: Option<String>,
}

#[derive(veil::Redactable)]
#[redact(fixed = 8)]
pub struct Token(String);

impl std::fmt::Display for Token {
    fn fmt(&self, fmt: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        fmt.write_str(&self.0)
    }
}

pub const VERSION: &str = veil_macros::__private_version!();
