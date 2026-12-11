pub trait EnumToString {
    fn as_str(&self) -> &'static str;
    fn as_dbg(&self) -> &'static str;
}

#[derive(enum_to_string_macros::EnumToString)]
pub enum Mode {
    Cold,
    Warm,
}
