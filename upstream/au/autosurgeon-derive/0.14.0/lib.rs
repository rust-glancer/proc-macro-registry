use autosurgeon::{Hydrate, Reconcile};

#[derive(Hydrate, Reconcile)]
pub struct Record {
    #[key]
    pub id: String,
    #[autosurgeon(rename = "label", missing = "crate::empty_label")]
    pub name: String,
}

fn empty_label() -> String {
    String::new()
}

#[derive(Hydrate, Reconcile)]
pub struct Unkeyed<T> {
    pub value: T,
}

#[derive(Hydrate, Reconcile)]
pub struct Wrapper(pub String);

#[derive(Hydrate)]
pub enum Choice {
    None,
    Number(u64),
}
