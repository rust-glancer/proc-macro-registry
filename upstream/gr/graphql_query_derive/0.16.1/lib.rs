use graphql_client::GraphQLQuery;

mod scalars {
    pub type Coordinate = String;
}

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "query.graphql",
    custom_scalars_module = "crate::scalars",
    response_derives = "Debug"
)]
pub struct Find;

pub fn build() -> graphql_client::QueryBody<find::Variables> {
    Find::build_query(find::Variables { id: 42 })
}
