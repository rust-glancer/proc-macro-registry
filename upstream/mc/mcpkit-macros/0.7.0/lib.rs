#[derive(mcpkit::ToolInput)]
pub struct Input {
    pub text: String,
}

pub struct Handler;

impl Handler {
    #[mcpkit::tool(description = "Count text", read_only)]
    async fn count(&self, text: String) -> usize {
        text.len()
    }

    #[mcpkit::prompt(description = "Greet someone")]
    async fn greet(&self, name: String) -> String {
        format!("Hello, {name}")
    }

    #[mcpkit::resource(uri_pattern = "memory://text", mime_type = "text/plain")]
    async fn text(&self) -> String {
        String::from("example")
    }
}
