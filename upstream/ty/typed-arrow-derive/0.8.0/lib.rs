use typed_arrow::{Record, Union};

#[derive(Record)]
pub struct Row {
    pub value: u64,
    pub text: Option<String>,
}

#[derive(Union)]
pub enum Field {
    Number(u64),
    Text(String),
}
