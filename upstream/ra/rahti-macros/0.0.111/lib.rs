use rahti::{Html, component, html, rpc, socket};

#[path = "src/jobs.rs"]
pub mod jobs;

#[component]
pub fn UserCard(name: &str) -> Html {
    html! { <article>@{name}</article> }
}

#[rpc]
pub async fn greet(name: String) -> String {
    format!("Hello {name}")
}

#[socket]
pub async fn chat(_socket: rahti::ws::Socket) {}
