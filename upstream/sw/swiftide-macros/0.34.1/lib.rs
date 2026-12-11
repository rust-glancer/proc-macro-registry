use swiftide::chat_completion::ToolOutput;
use swiftide::chat_completion::errors::ToolError;
use swiftide::traits::AgentContext;

mod transformer {
    #[swiftide::indexing_transformer(
        metadata_field_name = "chunks",
        derive(skip_default, skip_clone)
    )]
    pub struct Chunker {
        pub limit: Option<usize>,
    }
}

#[swiftide::tool(description = "Reports a count")]
pub async fn count(_context: &dyn AgentContext) -> Result<ToolOutput, ToolError> {
    Ok("3".into())
}

#[derive(Clone, swiftide::Tool)]
#[tool(description = "A counter", name = "counter", fn_name = "count")]
pub struct Counter {
    total: usize,
}

impl Counter {
    pub async fn count(&self, _context: &dyn AgentContext) -> Result<ToolOutput, ToolError> {
        Ok(self.total.to_string().into())
    }
}

pub fn tool() -> Box<dyn swiftide::chat_completion::Tool> {
    Counter { total: 3 }.into()
}

pub fn builder() -> transformer::ChunkerBuilder {
    let mut builder = transformer::Chunker::builder();
    builder.limit(12usize);
    builder
}
