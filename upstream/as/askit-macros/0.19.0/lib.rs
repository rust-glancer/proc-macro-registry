use agent_stream_kit::{
    ASKit, AgentContext, AgentData, AgentError, AgentSpec, AgentValue, AsAgent, async_trait,
};
use askit_macros::askit_agent;

#[askit_agent(name = "registry_witness", title = "Sample", category = "Tests")]
pub struct Sample {
    data: AgentData,
}

#[async_trait]
impl AsAgent for Sample {
    fn new(askit: ASKit, id: String, spec: AgentSpec) -> Result<Self, AgentError> {
        Ok(Self {
            data: AgentData::new(askit, id, spec),
        })
    }

    async fn process(
        &mut self,
        _ctx: AgentContext,
        _pin: String,
        _value: AgentValue,
    ) -> Result<(), AgentError> {
        Ok(())
    }
}

pub fn definition() -> agent_stream_kit::AgentDefinition {
    Sample::agent_definition()
}
