use bpf_script::error::Result;
use bpf_script::types::{AddToTypeDatabase, TypeDatabase};

#[derive(bpf_script_derive::AddToTypeDatabase)]
pub struct Record {
    pub key: u32,
    pub count: u64,
}

pub fn register(database: &mut TypeDatabase) -> Result<usize> {
    Record::add_to_database(database)
}
