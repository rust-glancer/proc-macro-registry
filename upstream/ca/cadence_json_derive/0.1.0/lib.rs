use serde_cadence::{FromCadenceValue, ToCadenceValue};

#[derive(ToCadenceValue, FromCadenceValue)]
pub struct Record {
    pub port: u64,
    pub host: String,
}

pub fn check(record: &Record) -> serde_cadence::Result<Record> {
    Record::from_cadence_value(&record.to_cadence_value()?)
}
