use user_doc::user_doc_fn;

#[user_doc_fn(chapter_num_slug(1, 2), chapter_name_slug("Guide", "Setup"))]
/// Loads the settings.
pub fn load() -> bool {
    true
}
