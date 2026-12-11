use llmkit_macros::ToolSchema;

#[derive(schemars::JsonSchema, ToolSchema)]
#[tool(description = "Read a value", name = "get_value")]
pub struct Query {
    pub id: String,
}

pub fn schema() -> serde_json::Value {
    <Query as llmkit_core::ToolSchema>::input_schema()
}

#[derive(schemars::JsonSchema, ToolSchema)]
pub struct ReadHTTP;

pub fn default_name() -> &'static str {
    <ReadHTTP as llmkit_core::ToolSchema>::tool_name()
}
