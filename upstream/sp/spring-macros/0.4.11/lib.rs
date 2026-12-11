use spring::config::Configurable;
use spring::plugin::service::Service;
use spring_web::ProblemDetails;

#[derive(Clone, Configurable)]
#[config_prefix = "server"]
pub struct Config {
    pub port: u16,
}

#[derive(Clone, Service)]
pub struct Store {
    pub cache: Option<u32>,
}

#[derive(Service)]
#[service(prototype)]
pub struct Job {
    pub id: u32,
}

#[derive(ProblemDetails)]
pub enum Failure {
    #[status_code(404)]
    Missing,
}

#[spring_macros::route("/health", method = "GET")]
async fn health() -> &'static str {
    "ok"
}

#[spring_macros::api_route("/status", method = "GET")]
async fn status() -> &'static str {
    "ready"
}

#[spring_macros::get("/example")]
pub async fn example() -> &'static str {
    "ready"
}

#[spring_macros::post_api("/example")]
pub async fn submit() -> &'static str {
    "accepted"
}
