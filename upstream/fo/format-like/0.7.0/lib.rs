use format_like::format_like;

macro_rules! append_text {
    ($sink:expr, $text:literal) => {{
        let mut sink = $sink;
        sink.push_str($text);
        sink
    }};
}

macro_rules! append_arg {
    ($sink:expr, $modifier:literal, $value:expr) => {{
        let mut sink = $sink;
        sink.push_str(&($value).to_string());
        sink
    }};
}

pub fn plain(sink: String) -> String {
    format_like!(append_text, [], sink, "size [raw]")
}

pub fn interpolated(sink: String, value: usize) -> String {
    format_like!(
        append_text,
        [('{', append_arg, false)],
        sink,
        "size {}",
        value
    )
}

pub fn empty(sink: String) -> String {
    format_like!(append_text, [('{', append_arg, false)], sink, "")
}
