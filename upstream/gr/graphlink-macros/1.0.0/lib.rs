use graphlink::define_schema;

pub struct Album {
    pub title: String,
}

pub struct Artist {
    pub name: String,
}

define_schema! {
    store: Catalog;
    model Album;
    model Artist {}
}

pub fn new_catalog() -> Catalog {
    Catalog::new()
}
