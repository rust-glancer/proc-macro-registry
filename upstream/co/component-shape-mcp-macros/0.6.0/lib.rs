use component_shape_mcp::{McpJsonSchema, McpSchema, McpToolInput};

#[derive(McpJsonSchema)]
pub struct Query {
    #[mcp(rename = "q", description = "Search text")]
    query: String,
    page: Option<u32>,
}

#[derive(McpJsonSchema)]
#[serde(transparent)]
pub struct Identifier {
    code: u64,
}

#[derive(McpToolInput)]
pub struct Task {
    #[mcp(alias = "q")]
    query: String,
    limit: Option<u32>,
    #[mcp(default = 3)]
    retries: u32,
}

pub fn schema() -> (McpSchema, McpSchema) {
    (Query::json_schema(), Task::input_schema())
}
