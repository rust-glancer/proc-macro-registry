use ar_row::deserialize::ArRowStruct;
use ar_row_derive::ArRowDeserialize;

#[derive(Default, ArRowDeserialize)]
pub struct Record {
    pub index: u64,
    pub label: String,
}

pub fn columns() -> Vec<String> {
    Record::columns_with_prefix("")
}
