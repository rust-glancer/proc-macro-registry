use std::path::PathBuf;

#[derive(generic_new::GenericNew)]
pub struct Entry {
    pub label: String,
    pub path: PathBuf,
    pub tags: Vec<String>,
    #[generic_new(ignore)]
    pub comments: String,
    #[generic_new(converter = |value| Into::into(value), ty = impl Into<usize>)]
    pub capacity: usize,
}
