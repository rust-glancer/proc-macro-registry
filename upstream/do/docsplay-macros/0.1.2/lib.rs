use docsplay::Display;

#[derive(Display)]
#[display("range {start}..{end}")]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

/// Status
#[derive(Display)]
#[prefix_enum_doc_attributes]
pub enum Status {
    /// Connected
    Connected,
    #[display("error {code}")]
    Error { code: u8 },
}

pub fn rendered(span: &Span, status: &Status) -> String {
    format!("{span} {status}")
}

#[derive(Display)]
#[display("value {_0}")]
pub struct Wrapper<T>(pub T);

pub fn rendered_wrapper<T: std::fmt::Display>(value: T) -> String {
    Wrapper(value).to_string()
}
