extern crate alloc;

codas_macros::export_coda!("fixtures/record.md");

pub fn example() -> RecordsData {
    RecordsData::Entry(Entry { count: 4 })
}
