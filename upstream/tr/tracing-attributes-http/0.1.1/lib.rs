use tracing::Level;

#[tracing_attributes_http::server_send(level = Level::INFO, name = "response", skip = [request])]
pub fn send(request: u8) -> u8 {
    request
}
