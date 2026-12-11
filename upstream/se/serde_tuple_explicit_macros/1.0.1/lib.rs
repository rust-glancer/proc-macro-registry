use serde_tuple_explicit::{DeserializeTuple, SerializeTuple};

#[derive(SerializeTuple, DeserializeTuple)]
pub struct Record {
    pub state: bool,
    pub count: u16,
}

pub fn check(record: &Record) -> Result<Record, serde_json::Error> {
    let mut output = Vec::new();
    let mut serializer = serde_json::Serializer::new(&mut output);
    record.serialize_tuple(&mut serializer)?;
    let mut deserializer = serde_json::Deserializer::from_slice(&output);
    Record::deserialize_tuple(&mut deserializer)
}
