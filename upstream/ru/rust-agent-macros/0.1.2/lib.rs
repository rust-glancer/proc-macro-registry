use rust_agent_framework::tool;

#[tool(description = "Reports a friendly greeting.", kind = "function")]
pub struct GreetingTool {
    pub greeting: String,
}

impl GreetingTool {
    async fn call(
        &self,
        _arguments: serde_json::Value,
    ) -> rust_agent_core::Result<rust_agent_core::ToolResult> {
        Ok(rust_agent_core::ToolResult::success(serde_json::json!({
            "greeting": self.greeting,
        })))
    }
}
