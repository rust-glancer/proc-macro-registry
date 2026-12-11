use fastmcp_derive::{JsonSchema, tool};
use fastmcp_rust::__private::{serde_json, server::ToolErrorKind};
use fastmcp_rust::{McpResult, serde};

#[derive(JsonSchema)]
pub struct Arguments {
    pub limit: u32,
}

#[derive(Clone, JsonSchema)]
pub enum Input<T>
where
    T: Clone + fastmcp_rust::__private::protocol::schema::JsonSchemaType,
{
    Value(T),
}

fn argument_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object",
        "properties": {"limit": {"type": "integer"}},
        "required": ["limit"]
    })
}

#[tool(name = "lookup", input_schema = self::argument_schema())]
pub fn lookup(limit: u32) -> u32 {
    limit
}

#[derive(serde::Serialize, JsonSchema)]
#[serde(crate = "fastmcp_rust::serde")]
pub struct Payload {
    pub value: u32,
}

fn translate(_kind: ToolErrorKind) -> Option<serde_json::Value> {
    Some(serde_json::json!({"message": "Unable to submit"}))
}

#[tool(output_schema = Payload, error_mapper = self::translate)]
pub fn submit() -> McpResult<Payload> {
    Ok(Payload { value: 1 })
}

pub fn schema() -> serde_json::Value {
    let _ = Input::<u32>::try_json_schema();
    let _ = __fastmcp_tool_input_schema_lookup();
    Arguments::json_schema()
}
