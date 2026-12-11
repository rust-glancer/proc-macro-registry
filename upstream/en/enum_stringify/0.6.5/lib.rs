use enum_stringify::EnumStringify;

#[derive(EnumStringify)]
#[enum_stringify(prefix = "Pre", suffix = "Post")]
pub enum Status {
    #[enum_stringify(rename = "ok")]
    Ready,
    Failed,
}

pub fn parse(value: &str) -> Result<String, String> {
    Ok(value.parse::<Status>()?.to_string())
}
