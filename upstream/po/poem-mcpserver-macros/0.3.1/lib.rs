pub struct Greeting;

#[poem_mcpserver::Tools]
impl Greeting {
    pub async fn greet(&self, name: String) -> poem_mcpserver::content::Text<String> {
        poem_mcpserver::content::Text(format!("Hello, {name}"))
    }
}

pub fn tools() -> Vec<poem_mcpserver::protocol::tool::Tool> {
    <Greeting as poem_mcpserver::tool::Tools>::list()
}
