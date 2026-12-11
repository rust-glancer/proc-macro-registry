use with_id::{WithId, WithRefId, WithStringId};

#[derive(WithId)]
pub struct Entry {
    pub id: u32,
    #[id]
    key: u64,
}

#[derive(WithStringId)]
pub struct Numeric {
    id: u32,
}

#[derive(WithRefId)]
pub struct Borrowed<'a> {
    #[id]
    key: &'a str,
}

pub fn prepare(entry: &Entry, numeric: &Numeric, borrowed: &Borrowed<'_>) -> (u64, String, String) {
    (entry.id(), numeric.id(), borrowed.id().to_owned())
}
