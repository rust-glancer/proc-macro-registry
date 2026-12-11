use hdi::prelude::*;

#[hdk_entry_helper]
pub struct Record {
    pub title: String,
}

#[hdk_entry_types(skip_hdk_extern = true)]
#[unit_enum(UnitEntry)]
pub enum EntryTypes {
    Record(Record),
}

#[dna_properties]
pub struct Settings {
    pub maximum: u32,
}

#[hdk_extern(infallible)]
pub fn answer() -> u32 {
    42
}

pub fn variants() -> impl Iterator<Item = UnitEntry> {
    UnitEntry::iter()
}

#[hdk_link_types(skip_no_mangle = true)]
pub enum Links {
    Draft,
    Published,
}

pub fn links() -> (u8, impl Iterator<Item = Links>) {
    (__num_link_types(), Links::iter())
}
