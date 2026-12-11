#[derive(serde::Serialize, serde_schema_derive::SchemaSerialize)]
pub struct Record {
    count: u32,
    name: String,
}

#[derive(serde::Serialize, serde_schema_derive::SchemaSerialize)]
pub enum Message {
    Finished,
    Text(String),
}

pub fn verify<S: serde_schema::Schema>(schema: &mut S) -> Result<S::TypeId, S::Error> {
    use serde_schema::SchemaSerialize as _;
    Record::schema_register(schema)?;
    Message::schema_register(schema)
}
