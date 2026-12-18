use myko::{myko_category, myko_in, myko_report_output, myko_view_item};
use std::sync::Arc;

#[myko_category]
pub struct Records;

#[myko_category]
pub struct Visible;

#[myko_in(Records, Visible)]
#[myko_view_item]
pub struct Record {
    pub id: Arc<str>,
    pub name: String,
}

#[myko_report_output]
pub struct Summary {
    pub count: usize,
}

pub fn identifier(row: &Record) -> Arc<str> {
    myko::prelude::WithId::id(row)
}
