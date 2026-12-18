use meilisearch_sdk::{documents::IndexConfig, settings::Settings};

#[derive(IndexConfig)]
pub struct MovieRecord {
    #[index_config(primary_key)]
    pub id: u32,
    #[index_config(displayed, searchable)]
    pub title: String,
    #[index_config(filterable, sortable, distinct)]
    pub category: String,
}

pub fn settings() -> (&'static str, Settings) {
    (MovieRecord::INDEX_STR, MovieRecord::generate_settings())
}
