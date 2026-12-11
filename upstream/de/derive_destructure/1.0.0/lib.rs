use derive_destructure::{destructure, remove_trait_impls};

#[derive(destructure, remove_trait_impls)]
pub struct Envelope<'a, T> {
    pub label: &'a str,
    pub data: T,
}

impl<T> Drop for Envelope<'_, T> {
    fn drop(&mut self) {}
}

pub fn into_parts<'a, T>(value: Envelope<'a, T>) -> (&'a str, T) {
    value.destructure()
}

pub fn into_data<T>(value: Envelope<'_, T>) -> T {
    value.remove_trait_impls().data
}

#[derive(remove_trait_impls)]
pub enum Record {
    Missing,
    Text(String),
    Number { value: i32 },
}

impl Drop for Record {
    fn drop(&mut self) {}
}

pub fn into_text(record: Record) -> Option<String> {
    match record.remove_trait_impls() {
        RecordWithoutTraitImpls::Text(text) => Some(text),
        _ => None,
    }
}
