use format::lazy_format;

pub fn named(count: usize, label: &'static str) -> impl core::fmt::Display {
    lazy_format!("{} {label}", count, label = label)
}

pub fn inline(count: usize) -> impl core::fmt::Display {
    lazy_format!(move |f| write!(f, "{}", count))
}
