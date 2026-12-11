#[derive(serde_query::Deserialize)]
pub struct Summary {
    #[query(".count")]
    pub count: u64,
}

#[derive(serde_query::DeserializeQuery)]
pub struct Data {
    #[query(".items.[].name")]
    pub names: Vec<String>,
}

pub fn names(query: serde_query::Query<'_, Data>) -> Vec<String> {
    let data: Data = query.into();
    data.names
}
