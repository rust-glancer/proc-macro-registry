use wincode::{SchemaRead, SchemaWrite};

#[derive(SchemaRead, SchemaWrite)]
pub struct Record {
    pub id: u32,
    pub message: String,
}

#[derive(SchemaRead, SchemaWrite)]
#[wincode(tag_encoding = "u8")]
pub enum Message {
    #[wincode(tag = 3)]
    Empty,
    Record(Record),
}

pub fn serialized_len(r: &Record) -> wincode::WriteResult<usize> {
    Record::size_of(r)
}
