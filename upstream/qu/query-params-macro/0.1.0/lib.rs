use query_params_macro::QueryParams;
use to_query_params::ToQueryParams;

#[derive(QueryParams)]
pub struct Search {
    #[query(required)]
    pub key: String,
    #[query(rename = "pageNo")]
    pub page: Option<u32>,
    #[query(exclude)]
    pub cache: bool,
}

pub fn pairs(query: &Search) -> Vec<(String, String)> {
    query.to_query_params()
}
