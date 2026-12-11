#[derive(serde::Deserialize, osauth::PaginatedResource)]
#[flat_collection]
pub struct Server {
    pub id: i64,
    #[resource_id]
    pub marker: String,
}

#[derive(osauth::QueryItem)]
pub enum Filter {
    #[query_item = "label"]
    DisplayName(String),
    #[query_item = "include-hidden"]
    IncludeHidden(bool),
}
