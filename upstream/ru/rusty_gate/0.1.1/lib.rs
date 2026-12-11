use rusty_gate::gates;

#[gates(get = "/health")]
fn health(_: &nous::GatesRequest<'_>) -> nous::Return {
    nous::Return {
        status: 200,
        message: String::from("ready"),
        content_type: Some(String::from("text/plain")),
        headers: None,
        encoding: None,
    }
}
