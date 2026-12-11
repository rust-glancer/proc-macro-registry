use enum_variants_strings::EnumVariantsStrings;

#[derive(EnumVariantsStrings)]
#[enum_variants_strings_transform(transform = "none")]
pub enum Request {
    #[enum_variants_strings_mappings("a", "alpha")]
    Alpha(String),
    Second {
        number: u32,
    },
}

pub fn round_trip(value: &str) -> Result<&'static str, &[&str]> {
    Ok(Request::from_str(value)?.to_str())
}
