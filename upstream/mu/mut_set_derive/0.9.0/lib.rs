#[mut_set::derive::item]
pub struct Entry {
    #[id]
    pub id: u32,
    pub value: String,
}

pub fn key(entry: &Entry) -> &EntryId {
    mut_set::Item::id(entry)
}
