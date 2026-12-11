use mcp_core_macros::tool_param;

pub fn resolve_title(title: tool_param!(Option<&str>, description = "Track name")) -> &str {
    title.unwrap_or("Untitled")
}

pub fn names(context: tool_param!(Vec<String>, hidden,)) -> Vec<String> {
    context
}
