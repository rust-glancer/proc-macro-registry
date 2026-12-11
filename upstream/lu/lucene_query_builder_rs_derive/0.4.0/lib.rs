use lucene_query_builder::QueryBuilder;

#[derive(QueryBuilder)]
pub struct Document {
    #[query_builder_field = "document_title"]
    pub title: String,
    #[query_builder_rename = "score"]
    pub rating: u32,
    #[query_builder_ignore]
    pub internal: bool,
}

pub fn query(title: &str) -> String {
    Document::query_builder()
        .title(title)
        .and()
        .score_range("2", "5")
        .build()
}
