use std::sync::Arc;

use tools_rs::{ToolSchema, tool};

#[derive(ToolSchema)]
pub struct Input {
    pub name: String,
}

pub struct AppState {
    pub greeting: String,
}

#[tool]
pub async fn greet(ctx: AppState, name: String) -> String {
    format!("{}, {name}", ctx.greeting)
}

#[tool]
pub async fn echo(message: String) -> String {
    message
}

pub async fn call_greet(state: Arc<AppState>, name: String) -> String {
    greet(state, name).await
}
