#[entity_async_graphql::gql_ent]
pub struct Book {
    pub title: String,
    pub pages: u32,
}

pub fn query(filter: GqlBookFilter) -> entity::Query {
    filter.into()
}
