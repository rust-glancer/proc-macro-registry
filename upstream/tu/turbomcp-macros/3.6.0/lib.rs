use turbomcp::__macro_support::turbomcp_core::handler::McpHandler;
use turbomcp::__macro_support::turbomcp_types::Tool;
use turbomcp::McpResult;
use turbomcp::prelude::server;

#[derive(Clone)]
pub struct Greeting;

#[server(name = "greeting", version = "1.0.0")]
impl Greeting {
    #[tool]
    async fn hello(&self, name: String) -> McpResult<String> {
        Ok(format!("Hello, {name}"))
    }
}

pub fn tools(server: &Greeting) -> Vec<Tool> {
    server.list_tools()
}
