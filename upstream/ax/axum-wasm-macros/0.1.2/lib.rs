#[axum_wasm_macros::wasm_compat]
pub async fn index() -> &'static str {
    "Hello"
}

pub fn router() -> axum::Router {
    axum::Router::new().route("/", axum::routing::get(index))
}
