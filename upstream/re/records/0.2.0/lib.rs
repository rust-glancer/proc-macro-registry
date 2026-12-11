#[records::record]
#[derive(Clone)]
pub struct Entry {
    label: String,
    pub(crate) quantity: u16,
}

pub fn tuple(entry: Entry) -> (String, u16) {
    entry.into()
}

#[records::record]
pub struct Record<T: Clone = u16> {
    value: T,
    count: u64,
}

pub fn to_tuple(record: Record<String>) -> (String, u64) {
    record.into()
}
