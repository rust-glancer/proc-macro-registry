use pl_hlist::{FromHList, HCons, HNil, IntoHList, ToHList};
use pl_hlist_derive::HListSupport;

#[derive(HListSupport)]
pub struct Record {
    pub id: u64,
    pub name: String,
    pub enabled: bool,
}

pub fn convert(record: Record) -> HCons<u64, HCons<String, HCons<bool, HNil>>> {
    record.into_hlist()
}
