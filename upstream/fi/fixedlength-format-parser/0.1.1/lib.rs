#[derive(fixedlength_format_parser::FixedLengthFormatParser)]
pub enum Record {
    #[record_type = "AA"]
    Header {
        #[field_starts = 2]
        #[field_length = 4]
        year: u16,
        #[field_length = 2]
        month: u8,
    },
    #[record_type = "ZZ"]
    Trailer {
        #[field_starts = 2]
        #[field_ends = 5]
        count: usize,
    },
}

pub fn header() -> Result<Record, RecordParseError> {
    "AA202610".parse()
}
