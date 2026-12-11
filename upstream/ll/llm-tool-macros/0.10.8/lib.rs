use llm_tool::{ToolRegistry, llm_tool};

#[derive(Clone)]
pub struct Status;

#[llm_tool]
impl Status {
    #[doc = "Report the current state."]
    #[llm_tool]
    pub fn report(&self) -> String {
        String::from("ready")
    }
}

pub fn registry(service: &Status) -> ToolRegistry {
    service.tool_registry()
}

pub fn register(service: &Status, registry: &mut ToolRegistry) {
    service.register_tools(registry);
}
