use std::fmt::Write;

pub fn verify(value: u32) -> Result<String, std::fmt::Error> {
    let mut text = inline_format::format!("value " value);
    inline_format::write!(text, " " value)?;
    inline_format::writeln!(text, "!" value)?;
    let _ = std::fmt::format(inline_format::format_args!("{} " value));
    Ok(text)
}
