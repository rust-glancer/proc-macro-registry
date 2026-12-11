use dioxus_tw_components_sorttable_macro::Row;

#[allow(dead_code)]
pub enum KeyType {
    String(String, bool),
    UnsignedInteger(u128, bool),
}

pub trait ToTableData {
    fn headers_to_strings() -> Vec<impl ToString>;
    fn to_keytype(&self) -> Vec<KeyType>;
}

#[derive(Row)]
pub struct Record {
    #[row(header = "User name", nosort)]
    pub login: String,
    pub count: u64,
}

pub fn row(record: &Record) -> Vec<KeyType> {
    record.to_keytype()
}
