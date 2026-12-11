mod schema {
    cynic::use_schema!("schema.graphql");
}

#[derive(cynic::Scalar)]
pub struct Weight(i32);

#[derive(cynic::QueryVariables, cynic::QueryVariableLiterals)]
pub struct Params {
    seconds: i32,
}

#[derive(cynic::QueryFragment)]
#[cynic(schema_path = "schema.graphql", variables = Params)]
pub struct Query {
    #[arguments(seconds: $seconds)]
    pub length: i32,
}

pub fn check() -> cynic::Operation<Query, Params> {
    use cynic::QueryBuilder;
    Query::build(Params { seconds: 4 })
}

#[derive(cynic::Enum)]
#[cynic(schema_path = "schema.graphql")]
pub enum Color {
    Red,
    Green,
}

pub fn check_enum_marker() {
    fn needs_marker<E: cynic::Enum<SchemaType = schema::Color>>() {}
    needs_marker::<Color>();
}
