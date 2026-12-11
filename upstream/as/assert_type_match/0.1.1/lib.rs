use assert_type_match::assert_type_match;

pub mod foreign {
    pub struct Record {
        pub code: u16,
    }
}

#[assert_type_match(foreign::Record, from)]
pub struct Record {
    pub code: u16,
}

#[assert_type_match(foreign::Record, test_only, skip_types)]
pub struct Record {
    pub code: u64,
}

pub fn convert(input: foreign::Record) -> Record {
    input.into()
}
