use blazingly::{
    DependencyError, NoContent, OperationDescriptor, Provider, ValidationErrors, api_error,
    api_model, get, operation, provider,
};

#[get("/status", id = "status.read", summary = "Read status")]
pub fn status() -> NoContent {
    NoContent
}

#[operation(method = TRACE, path = "/status", id = "status.trace")]
pub fn trace_status() -> NoContent {
    NoContent
}

#[provider(singleton)]
pub fn settings() -> u32 {
    123
}

#[provider(transient)]
pub async fn fetched() -> Result<u32, DependencyError> {
    Ok(456)
}

#[api_error]
pub enum Failure {
    #[status(429)]
    #[code("rate_limit")]
    #[message("Too many calls")]
    #[header("retry-after", "30")]
    Limited,
}

pub fn descriptor() -> OperationDescriptor {
    status::descriptor()
}

pub fn providers() -> (Provider, Provider) {
    (settings::provider(), fetched::provider())
}

#[api_model(rename_all = "camelCase", validate_with = validate_settings)]
pub struct Config {
    pub public_name: String,
}

fn validate_settings(_config: &Config) -> Result<(), ValidationErrors> {
    Ok(())
}

#[api_model(borrowed)]
pub struct View<'a> {
    pub message: &'a str,
}
