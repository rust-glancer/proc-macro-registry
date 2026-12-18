#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use rmcp::{
        ServerHandler,
        handler::server::common::schema_for_empty_input,
        model::{JsonObject, PromptArgument, PromptMessage, Role},
        prompt, prompt_handler, prompt_router, tool, tool_handler, tool_router,
    };

    fn input() -> Arc<JsonObject> {
        schema_for_empty_input()
    }

    fn output() -> Arc<JsonObject> {
        schema_for_empty_input()
    }

    #[derive(Clone)]
    struct ToolApi;

    #[tool_router(router = api_tools)]
    impl ToolApi {
        #[tool(name = "lookup", input_schema = input(), output_schema = output())]
        fn find(&self) -> String {
            "found".into()
        }
    }

    #[tool_handler(router = Self::api_tools())]
    impl ServerHandler for ToolApi {}

    #[derive(Clone)]
    struct AutomaticApi;

    #[tool_router(server_handler)]
    impl AutomaticApi {
        #[tool(description = "Return a short greeting.")]
        fn hello(&self) -> String {
            "hi".into()
        }
    }

    struct QualifiedApi;

    #[tool_router(router = routes, vis = "pub(crate)")]
    impl QualifiedApi {
        pub fn new() -> Self {
            Self
        }

        #[rmcp::tool(title = "Run", annotations(read_only_hint = true))]
        async fn run(&self) -> String {
            "running".to_owned()
        }
    }

    fn arguments() -> Option<Vec<PromptArgument>> {
        Some(vec![PromptArgument::new("topic")])
    }

    const DESCRIPTION: &str = "Return a greeting prompt.";

    #[derive(Clone)]
    struct PromptApi;

    #[prompt_router(vis = "pub")]
    impl PromptApi {
        #[prompt(arguments = arguments(), description = "Return a greeting prompt.")]
        fn greet(&self) -> Vec<PromptMessage> {
            vec![PromptMessage::new_text(Role::Assistant, "hello")]
        }
    }

    #[prompt_handler(router = Self::prompt_router())]
    impl ServerHandler for PromptApi {}

    #[test]
    fn metadata_and_public_routing_apis() {
        let metadata = ToolApi::find_tool_attr();
        assert_eq!(metadata.name, "lookup");
        assert!(metadata.output_schema.is_some());
        assert_eq!(ToolApi::api_tools().list_all().len(), 1);
        assert!(ToolApi.get_tool("lookup").is_some());
        assert!(ToolApi.get_info().capabilities.tools.is_some());
        assert!(AutomaticApi.get_info().capabilities.tools.is_some());

        let _: QualifiedApi = QualifiedApi::new();
        assert_eq!(QualifiedApi::routes().list_all().len(), 1);

        let prompt = PromptApi::greet_prompt_attr();
        assert_eq!(prompt.description.as_deref(), Some(DESCRIPTION));
        assert_eq!(prompt.arguments.unwrap()[0].name, "topic");
        assert_eq!(PromptApi::prompt_router().list_all().len(), 1);
        assert!(PromptApi.get_info().capabilities.prompts.is_some());
    }
}
