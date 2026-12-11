#![cfg(test)]

use laravel::{config::Section, errors::Status, http::StatusCode};

const DEFAULT_PORT: u16 = 8080;

#[derive(Section)]
struct Settings {
    #[env("WEB_PORT")]
    #[section(default = DEFAULT_PORT)]
    port: u16,
}

#[derive(Debug, Status)]
#[status(StatusCode::BAD_REQUEST)]
enum ExampleError {
    #[status(StatusCode::NOT_FOUND)]
    Missing,
}

impl std::fmt::Display for ExampleError {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(output, "missing")
    }
}

impl std::error::Error for ExampleError {}

#[test]
fn generated_configuration_contract() {
    let _: fn(&laravel::config::Env) -> Settings = Settings::from_env;
    assert_eq!(Settings::default().port, DEFAULT_PORT);
    let _: &dyn std::error::Error = &ExampleError::Missing;
}

const ASSETS: laravel::embed::Embedded = laravel::embed!("assets");

#[laravel::test]
async fn macro_callers_can_use_embedded_assets() {
    let _: laravel::embed::Embedded = ASSETS;
}
