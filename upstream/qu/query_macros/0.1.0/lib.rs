#[derive(query::macros::IntoMutArguments)]
pub struct Filters {
    pub id: i64,
    pub label: String,
}
