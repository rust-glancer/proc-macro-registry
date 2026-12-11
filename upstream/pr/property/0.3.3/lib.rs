use property::Property;

#[derive(Property)]
#[property(get(public), mut(disable))]
pub struct Row {
    #[property(get(type = "ref"), set(crate, type = "replace"), ord(_0))]
    count: u16,
    label: String,
    bytes: Vec<u8>,
    #[property(skip)]
    _private: bool,
}

pub fn replace_count(row: &mut Row, value: u16) -> u16 {
    row.set_count(value)
}

pub fn set_bytes(row: &mut Row, bytes: Vec<u8>) {
    row.set_bytes(bytes);
}

#[derive(Property)]
#[property(mut(disable))]
pub struct Wide {
    #[property(mut(public))]
    count: u128,
    optional: Option<u128>,
}

pub fn current_count(row: &mut Wide) -> (u128, Option<u128>) {
    *row.mut_count() += 1;
    (row.count(), row.optional())
}
