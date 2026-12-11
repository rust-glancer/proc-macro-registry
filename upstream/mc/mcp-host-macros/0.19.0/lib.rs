use mcp_host::macros::schemars::{self, JsonSchema};
use mcp_host::prelude::*;
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize, JsonSchema)]
struct Params {
    value: String,
}

pub struct Host;

#[mcp_router]
impl Host {
    #[mcp_tool(name = "status", read_only = true, visible = "true")]
    async fn status(&self, _ctx: Ctx<'_>, args: Parameters<Params>) -> ToolResult {
        Ok(ToolOutput::text(args.0.value))
    }

    #[mcp_prompt(name = "hello", argument(name = "name", required = true))]
    async fn hello(&self, _ctx: Ctx<'_>, _args: Value) -> PromptResult {
        prompt_messages(vec![user_message("hello")])
    }

    #[mcp_resource(name = "config", uri = "config:///settings")]
    async fn config(&self, _ctx: Ctx<'_>) -> ResourceResult {
        Ok(vec![text_resource("config:///settings", "{}")])
    }

    #[mcp_resource_template(name = "record", uri_template = "record:///{id}")]
    async fn record(&self, _ctx: Ctx<'_>) -> ResourceResult {
        Ok(Vec::new())
    }
}

pub mod tools {
    mcp_host::auto_tools!(super::Host, "routes");
}

pub mod prompts {
    mcp_host::auto_prompts!(super::Host, "routes");
}

pub mod resources {
    mcp_host::auto_resources!(super::Host, "routes");
}

pub mod resource_templates {
    mcp_host::auto_resource_templates!(super::Host, "routes");
}
