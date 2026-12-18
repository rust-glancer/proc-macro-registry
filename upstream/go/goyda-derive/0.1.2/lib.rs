use goyda::{Component, page};

#[page("/catalog")]
pub fn catalog() -> Component {
    Component::text(|| String::from("Catalog"))
}
