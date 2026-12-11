use rs_macros::JsonSchemaOneOf;
use serde::Serialize;

#[derive(JsonSchemaOneOf)]
pub enum RenderMode {
    Draft,
    Final,
}

#[derive(JsonSchemaOneOf, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Selection {
    MostRecent,
    FirstAvailable,
}

pub fn witness() -> (schemars::schema::RootSchema, schemars::schema::RootSchema) {
    (
        schemars::schema_for!(RenderMode),
        schemars::schema_for!(Selection),
    )
}
