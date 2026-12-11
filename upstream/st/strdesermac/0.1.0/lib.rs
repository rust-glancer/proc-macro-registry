use strdeser::Deserializable;
use strdesermac::DeserializeStruct;

#[derive(DeserializeStruct)]
pub struct Record {
    pub name: String,
    pub count: u32,
}

pub fn load(fields: Vec<(String, String, String)>) -> Record {
    Record::deserialize_struct(fields)
}
