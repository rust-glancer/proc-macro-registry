#![allow(unused_variables, unused_mut)]

use sort_derive::Sort;

pub trait Sort: Sized {
    fn sort(self, property: impl ToString) -> Self;

    fn sort_with(self, property: impl ToString, order: SortOrder) -> Self;

    fn pattern(self, pattern: impl ToString) -> Self;
}

#[derive(Sort)]
pub struct Query;

pub enum SortOrder {
    Descending,
}

pub fn sort_example() -> Query {
    Query
        .sort("name")
        .sort_with("name", SortOrder::Descending)
        .pattern("all")
}
