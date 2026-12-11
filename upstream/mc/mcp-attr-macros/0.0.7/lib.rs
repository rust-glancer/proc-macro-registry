use mcp_attr::Result;
use mcp_attr::server::builder::Route;
use mcp_attr::server::{McpServer, mcp_server, prompt, resource, route, tool};

#[tool("summary")]
pub async fn summary_text(title: String) -> Result<String> {
    Ok(title)
}

#[prompt]
async fn summary_prompt() -> Result<&'static str> {
    Ok("ready")
}

#[resource("test://summary", mime_type = "text/plain")]
async fn summary_resource() -> Result<String> {
    Ok(String::new())
}

pub fn declarations() -> Result<[Route; 3]> {
    Ok(route![summary_text, summary_prompt, summary_resource])
}

pub struct Status;

#[mcp_server]
impl McpServer for Status {
    #[tool]
    async fn report(&self, title: String) -> Result<String> {
        Ok(title)
    }
}

pub async fn report(status: &Status, title: String) -> Result<String> {
    status.report(title).await
}
