use struct_map::ToHashMap;

#[derive(to_hash_map::ToHashMap)]
pub struct Record {
    pub title: String,
    pub revision: u8,
}

pub fn rotate(record: &Record) -> Result<Record, struct_map::StructMapError> {
    Record::from_map(record.to_map())
}
