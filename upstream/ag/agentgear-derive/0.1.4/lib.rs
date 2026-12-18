use agentgear::PluginHost;

#[derive(PluginHost)]
#[plugin(name = "example", embed = false, instructions_fn = guidance)]
pub struct Host;

fn guidance() -> Option<String> {
    Some("Example".into())
}
