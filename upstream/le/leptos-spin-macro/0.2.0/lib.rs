use leptos::ServerFnError;
use leptos_spin_macro::server;

#[server(name = EchoRequest, prefix = "/api")]
pub async fn echo(message: String) -> Result<String, ServerFnError> {
    Ok(message)
}

pub fn input(value: String) -> EchoRequest {
    EchoRequest { message: value }
}
