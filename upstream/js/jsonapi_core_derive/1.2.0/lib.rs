use jsonapi_core::{JsonApi, ResourceObject, SortKey};

#[derive(JsonApi)]
#[jsonapi(type = "articles")]
pub struct Article {
    #[jsonapi(id)]
    pub id: Option<String>,
    #[jsonapi(rename = "word-count")]
    pub words: u32,
}

#[derive(SortKey)]
pub enum Ordering {
    #[sort(rename = "created", alias = "date")]
    Created,
}

pub fn metadata() -> jsonapi_core::TypeInfo {
    Article::type_info()
}
