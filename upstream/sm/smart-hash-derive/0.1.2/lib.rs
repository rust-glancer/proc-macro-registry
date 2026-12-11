use smart_hash::traits::SmartHash as _;
use smart_hash::SmartHash;

#[derive(SmartHash)]
pub struct Record {
    pub name: String,
    pub revision: u16,
}

pub fn selected_fields(record: &Record) -> RecordOpt {
    record.into_option()
}
