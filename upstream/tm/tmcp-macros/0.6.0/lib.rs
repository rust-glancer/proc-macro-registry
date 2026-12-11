use serde::{Deserialize, Serialize};
use tmcp::{Group, group, mcp_server, tool, tool_params, tool_result};
use tmcp_macros::{with_basename, with_meta, with_open_meta};

#[tool_params]
pub struct Params {
    pub id: u32,
}

#[tool_result]
pub struct Reply {
    pub value: u32,
}

#[derive(Serialize, Deserialize)]
#[with_meta]
pub struct Closed {
    pub id: u32,
}

#[derive(Serialize, Deserialize)]
#[with_open_meta]
pub struct Open {
    pub id: u32,
}

#[derive(Serialize, Deserialize)]
#[with_basename]
pub struct Named {
    pub id: u32,
}

pub struct Basic;

#[mcp_server(name = "witness")]
impl Basic {
    #[tool]
    async fn echo(&self) -> ::tmcp::ToolResult<Reply> {
        Ok(Reply { value: 1 })
    }
}

#[derive(Group)]
#[group(name = "utilities", description = "Examples", show_deactivator = false)]
pub struct Utilities;

#[group]
impl Utilities {
    #[tool]
    async fn read(&self) -> ::tmcp::ToolResult<Reply> {
        Ok(Reply { value: 2 })
    }
}

pub struct Forward {
    pub inner: Basic,
}

#[tmcp::delegate_server_handler(self.inner)]
impl ::tmcp::ServerHandler for Forward {}

#[tool(title = "Echo")]
pub async fn echo(state: &u32) -> ::tmcp::ToolResult<Reply> {
    Ok(Reply { value: *state })
}

#[tmcp::tool_group(state = u32, tools = [echo])]
pub struct Tools;
