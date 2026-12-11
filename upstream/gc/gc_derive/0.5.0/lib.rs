use gc::{Finalize, Gc, Trace};

#[derive(Finalize)]
pub enum Slot<T>
where
    T: Clone,
{
    Used(T),
    Free,
}

pub struct Local;

#[derive(Trace, Finalize)]
pub struct Record {
    pub value: Gc<u32>,
    #[unsafe_ignore_trace]
    pub local: Local,
}

#[derive(Trace, Finalize)]
pub struct Marker;

pub fn keep(value: u32) -> Gc<Record> {
    Gc::new(Record {
        value: Gc::new(value),
        local: Local,
    })
}

#[derive(Trace, Finalize)]
pub enum Entry {
    Value(Gc<u32>),
    Empty(#[unsafe_ignore_trace] Local),
}

pub fn keep_entry(value: u32) -> Gc<Entry> {
    Gc::new(Entry::Value(Gc::new(value)))
}
