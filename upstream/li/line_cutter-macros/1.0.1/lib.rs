use line_cutter::{PositionalEncoded, PositionalText};

#[derive(PositionalText)]
pub struct Record {
    #[positional_field(start = 1, size = 4)]
    pub code: String,
    #[positional_field(start = 5, size = 8)]
    pub label: String,
}

pub fn decode(line: &str) -> Result<Record, line_cutter::DecodeError> {
    Record::decode(line)
}
