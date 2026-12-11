use destructure::{Destructure, DestructureRef, Mutation};

#[derive(Destructure, DestructureRef, Mutation)]
pub struct Book {
    title: String,
    #[destructure(skip)]
    revision: u32,
}

pub fn update(mut book: Book) -> (Book, String) {
    book.substitute(|parts| *parts.revision += 1);
    let title = book.as_destruct().title.clone();
    (book.into_destruct().freeze(), title)
}
