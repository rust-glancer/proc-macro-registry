use reactive_stores::{Patch, Store, StoreField};

#[derive(Clone, Debug, Store, Patch)]
pub struct Board {
    pub name: String,
    #[store(key: usize = |entry| entry.id)]
    pub entries: Vec<Entry>,
    #[store(skip)]
    pub cache: bool,
}

#[derive(Clone, Debug, reactive_stores_macro::Patch)]
pub struct Entry {
    pub id: usize,
    #[patch(|old, new| *old = new)]
    pub text: String,
}

pub fn name(board: Store<Board>) -> impl StoreField<Value = String> {
    board.name()
}

#[derive(Patch)]
pub struct Wrapped(#[patch(|old, new| *old = new)] pub u32);

pub fn patchable(value: Wrapped) -> impl reactive_stores::PatchField {
    value
}
