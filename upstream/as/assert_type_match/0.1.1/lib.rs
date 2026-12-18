use assert_type_match::assert_type_match;

pub mod foreign {
    pub enum Value<T = u8>
    where
        T: Clone,
    {
        Empty,
        One(T),
    }

    pub struct Bytes(pub u8);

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

#[assert_type_match(foreign::Value, from)]
pub enum Value<T = u8>
where
    T: Clone,
{
    Empty,
    One(T),
}

#[assert_type_match(foreign::Value, test_only)]
pub enum Value<T: Clone> {
    Empty,
    One(T),
}

#[assert_type_match(foreign::Bytes, skip_name, from, test_only = false)]
pub struct Local(pub u8);

pub fn convert_both(input: Value<u16>, bytes: foreign::Bytes) -> (foreign::Value<u16>, Local) {
    (input.into(), bytes.into())
}
