use entity::{EntBuilder, IntoValue, TryFromValue, ValueLike, simple_ent};

#[simple_ent]
pub struct Book {
    title: String,
}

#[derive(ValueLike, IntoValue, TryFromValue)]
pub struct Key;

pub fn book(title: String) -> Book {
    Book::build().title(title).finish().expect("title provided")
}
