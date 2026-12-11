#![allow(dead_code)]

use modql::field::HasFields;
use modql::filter::{FilterNodes, IntoFilterNodes, OpValsString};
use modql_macros::{Fields, SeaFieldValue, SqliteFromRow, SqliteFromValue, SqliteToValue};

#[derive(Fields, SqliteFromRow)]
pub struct Contact {
    name: String,
    #[field(skip)]
    cached: u32,
}

#[derive(FilterNodes)]
pub struct Search {
    name: Option<OpValsString>,
}

#[derive(SeaFieldValue, SqliteFromValue, SqliteToValue)]
pub enum Role {
    Staff,
    Guest,
}

pub fn columns() -> &'static [&'static str] {
    Contact::field_names()
}

pub fn filters(search: Search) -> Vec<modql::filter::FilterNode> {
    search.filter_nodes(None)
}
