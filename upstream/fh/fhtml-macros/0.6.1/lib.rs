pub const READY: &str = fhtml::concat!(<p>{1}</p>);

pub fn formatted(value: &str) -> String {
    std::fmt::format(fhtml::format_args!(<p>{value}</p>))
}

pub fn formatted_line(value: &str) -> String {
    std::fmt::format(fhtml::format_args_nl!({ value }))
}
