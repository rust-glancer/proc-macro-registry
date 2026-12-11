use agentai::tool::{Tool, ToolBox, ToolError, ToolResult, toolbox};

pub struct Local;

#[toolbox]
impl Local {
    /// Returns a fixed local value.
    #[tool(name = "ready", strict = true)]
    async fn state(&self) -> ToolResult {
        Ok("ready".to_owned())
    }
}

pub fn check() -> Result<Vec<Tool>, ToolError> {
    Local.tools_definitions()
}
