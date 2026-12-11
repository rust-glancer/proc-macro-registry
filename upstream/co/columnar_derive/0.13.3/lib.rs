use columnar::{Columnar, Index};

#[derive(Columnar)]
pub struct Record<T> {
    pub count: u64,
    pub value: T,
}

#[derive(Clone, Copy, Columnar)]
pub struct Ending;

pub fn count(records: &RecordContainer<Vec<u64>, Vec<u32>>) -> u64 {
    *records.get(0).count
}
