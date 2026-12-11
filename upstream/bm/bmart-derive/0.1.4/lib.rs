use bmart::tools::{EnumStr, Sorting};

#[derive(Sorting)]
pub struct Entry {
    pub id: u32,
    pub data: String,
}

#[derive(Sorting)]
#[sorting(id = "name")]
pub struct NamedEntry<'a> {
    pub name: &'a str,
}

#[derive(EnumStr)]
#[enumstr(rename_all = "CamelCase")]
pub enum Mode {
    Regular,
    #[enumstr(rename = "extra")]
    #[enumstr(alias = "legacy")]
    Additional,
    #[enumstr(skip)]
    Internal,
}

#[derive(EnumStr)]
pub enum PathType {
    FastPath,
    SlowPath,
}
