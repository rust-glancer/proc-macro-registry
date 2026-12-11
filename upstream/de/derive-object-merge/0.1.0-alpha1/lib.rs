extern crate derive_object_merge;
extern crate object_merge;

#[derive(derive_object_merge::Merge)]
pub struct Entry {
    pub title: String,
    #[combine]
    pub tags: Vec<String>,
    #[ignore]
    pub scratch: u8,
}

pub fn merge(target: &mut Entry, template: &Entry) {
    object_merge::Merge::merge(target, template);
}
