use hooq::source_excerpt_helpers::{
    excerpted_pretty_stringify, one_line_stringify, pretty_stringify, truncate_lit_str,
};

#[hooq::hooq(flavor = "default")]
pub fn sample() -> Result<u32, std::io::Error> {
    Ok(42)
}

pub fn snippets() -> (&'static str, &'static str, &'static str, usize) {
    (
        pretty_stringify!(42),
        one_line_stringify!(42),
        excerpted_pretty_stringify!(42),
        truncate_lit_str!("example".len()),
    )
}
