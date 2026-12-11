use mocopr_core::{PromptGenerator, ResourceReader, ToolExecutor, types};
use std::collections::HashMap;

#[derive(mocopr_macros::Tool)]
#[tool(name = "sample")]
pub struct Sample;

#[async_trait::async_trait]
impl ToolExecutor for Sample {
    async fn execute(
        &self,
        _: Option<serde_json::Value>,
    ) -> mocopr_core::Result<types::ToolsCallResponse> {
        unimplemented!()
    }
}

#[derive(mocopr_macros::Resource)]
pub struct Manual;

#[async_trait::async_trait]
impl ResourceReader for Manual {
    async fn read_resource(&self) -> mocopr_core::Result<Vec<types::ResourceContent>> {
        Ok(Vec::new())
    }
}

#[derive(mocopr_macros::Prompt)]
pub struct Guide;

#[async_trait::async_trait]
impl PromptGenerator for Guide {
    async fn generate_prompt(
        &self,
        _: Option<HashMap<String, String>>,
    ) -> mocopr_core::Result<types::PromptsGetResponse> {
        unimplemented!()
    }
}
