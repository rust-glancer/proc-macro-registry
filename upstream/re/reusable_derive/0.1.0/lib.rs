use lock_free_freelist::Reusable;

#[derive(Reusable)]
pub struct Entry(pub String);

pub fn replace(entry: &mut Entry, label: String) {
    entry.set_new_val(Entry(label));
}
