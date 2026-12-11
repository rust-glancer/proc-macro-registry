#[derive(Clone)]
pub struct ApiState;

#[axum_typed_routing::route(GET "/info/{id}" with ApiState)]
pub async fn info(id: u32) -> String {
    format!("{id}")
}

#[axum_typed_routing::api_route(GET "/status")]
pub async fn status() -> &'static str {
    "ok"
}

#[axum_typed_routing::route(GET "/inferred/{id}")]
pub async fn inferred(_state: axum::extract::State<ApiState>, id: u32) -> String {
    format!("{id}")
}
