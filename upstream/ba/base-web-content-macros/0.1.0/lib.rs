#[derive(base_web_content::FieldValue)]
pub enum Mode {
    #[content(rename = "manual")]
    Manual,
    Auto,
}

#[derive(base_web_content::Content)]
pub struct Form {
    pub mode: Mode,
    pub title: String,
    pub subtitle: Option<String>,
    pub lines: Vec<String>,
    pub optional_lines: Option<Vec<String>>,
}

pub fn limit() -> Option<usize> {
    <Form as base_web_content::Content>::body_size_limit(
        base_web_content::ContentFormat::UrlEncoded,
    )
}
