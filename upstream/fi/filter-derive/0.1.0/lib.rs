#![allow(unused_variables, unused_mut)]

use filter_derive::Filter;

pub trait Filter: Sized {
    fn filter<T: IntoIterator>(self, property: impl ToString, value: T) -> Self
    where
        T::Item: ToString;

    fn filter_with<T: IntoIterator>(
        self,
        property: impl ToString,
        filter: impl ToString,
        value: T,
    ) -> Self
    where
        T::Item: ToString;

    fn pattern(self, pattern: impl ToString) -> Self;
}

#[derive(Filter)]
pub struct Query;

pub fn filter_example() -> Query {
    Query
        .filter("id", [42])
        .filter_with("id", "eq", [42])
        .pattern("all")
}
