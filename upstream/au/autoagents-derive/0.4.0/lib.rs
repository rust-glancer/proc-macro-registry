use autoagents::core::tool::{ToolCallError, ToolRuntime};

#[derive(serde::Serialize, serde::Deserialize, autoagents_derive::ToolInput)]
pub struct EchoInput {
    #[input(description = "Message")]
    pub text: String,
}

#[derive(serde::Serialize, serde::Deserialize, autoagents_derive::AgentOutput)]
pub struct Reply {
    #[output(description = "Result")]
    pub ok: bool,
}

#[autoagents_derive::tool(name = "echo", description = "Echoes text", input = EchoInput)]
pub struct Echo;

#[autoagents::async_trait]
impl ToolRuntime for Echo {
    async fn execute(&self, args: serde_json::Value) -> Result<serde_json::Value, ToolCallError> {
        Ok(args)
    }
}

#[autoagents_derive::agent(name = "reader", description = "Reads text", tools = [Echo], output = Reply)]
#[derive(Clone, Default, autoagents_derive::AgentHooks)]
pub struct Reader;
