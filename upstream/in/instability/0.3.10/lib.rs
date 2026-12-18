use instability::{stable as stable_api, unstable as gated_api};

#[gated_api]
pub struct Format {
    pub code: u8,
}

#[gated_api(feature = "format", issue = "#12")]
pub fn experimental_format() -> u8 {
    7
}

#[stable_api(since = "1.0", issue = "#13")]
pub fn format_code() -> u8 {
    Format {
        code: experimental_format(),
    }
    .code
}

#[test]
fn aliases_keep_the_api_available_inside_the_crate() {
    assert_eq!(format_code(), 7);
}

#[stable_api]
pub use crate::Format as OutputFormat;
