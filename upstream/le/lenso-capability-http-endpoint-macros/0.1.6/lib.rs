use lenso_capability_http_endpoint::{
    EndpointHandleInvocationError, Json, endpoint, openapi_operation,
};

#[derive(Clone)]
pub struct Provider;

#[endpoint(standalone)]
impl Provider {
    #[get("health", "/health")]
    async fn health(&self) -> Result<Json<bool>, EndpointHandleInvocationError> {
        Ok(Json(true))
    }
}

pub const OPERATION: &str = openapi_operation!({ deprecated: true });
