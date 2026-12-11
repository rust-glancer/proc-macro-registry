use rhine_schema_derive::JsonSchema;

pub trait JsonSchema {
    fn json_schema() -> serde_json::Value;
}

#[derive(JsonSchema)]
#[schema(name = "search", description = "Search records", strict = true)]
pub struct Request {
    pub query: String,
}

pub fn schema() -> serde_json::Value {
    Request::json_schema()
}

#[derive(JsonSchema)]
#[schema(inner = true)]
pub struct Query {
    pub text: String,
}
