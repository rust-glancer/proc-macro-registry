#[derive(Default)]
pub struct Options {
    pub label: String,
    pub count: u8,
}

pub fn with_label(label: String) -> Options {
    with_literal::with!(count: 4, label, ..)
}

pub fn increment(original: Options, count: u8) -> Options {
    with_literal::with!(count, ..original)
}
