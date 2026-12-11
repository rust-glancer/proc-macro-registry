use juniper::{Executor, FieldResult};
use juniper_from_schema::graphql_schema;

pub struct Context;
impl juniper::Context for Context {}

graphql_schema! {
    schema { query: Query }
    type Query {
        helloWorld: String! @juniper(ownership: "owned")
    }
}

pub struct Query;

impl QueryFields for Query {
    fn field_hello_world(&self, _: &Executor<'_, Context>) -> FieldResult<String> {
        Ok("hello".into())
    }
}

pub fn schema() -> Schema {
    Schema::new(Query, juniper::EmptyMutation::new())
}
