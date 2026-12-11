#[ters::ters]
pub struct Entry<T> {
    /// The entry's name.
    #[get]
    #[set]
    pub name: T,
    #[get(deref)]
    pub count: u32,
}
