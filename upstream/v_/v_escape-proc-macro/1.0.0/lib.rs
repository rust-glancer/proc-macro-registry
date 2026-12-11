use v_escape::escape;

escape! {
    '"' -> "&quot;",
    '<' -> "&lt;",
    '&' -> "&amp;"
}

pub fn exercise(data: &str) -> (String, String, Vec<u8>) {
    let rendered = escape_fmt(data).to_string();
    let mut string = String::new();
    escape_string(data, &mut string);
    let mut bytes = Vec::new();
    escape_bytes(data.as_bytes(), &mut bytes);
    (rendered, string, bytes)
}
