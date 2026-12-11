use gset::Getset;

#[derive(Getset)]
pub struct Store<T> {
    /// Items in the store.
    #[getset(get_deref, vis = "pub")]
    #[getset(get_deref_mut, vis = "pub")]
    #[getset(set_own, vis = "pub")]
    items: Vec<T>,
    #[getset(get_copy, vis = "pub")]
    count: u32,
}

pub fn count(store: Store<u8>) -> u32 {
    store.set_items(vec![2]).count()
}
