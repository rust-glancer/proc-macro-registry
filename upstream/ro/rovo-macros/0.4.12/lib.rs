use rovo::aide::axum::IntoApiResponse;
use rovo::extract::State;
use rovo::response::Json;
use rovo::{Router, routing::get, rovo};

#[derive(Clone)]
pub struct AppState;

#[rovo]
async fn health() -> impl IntoApiResponse {
    Json(())
}

#[rovo]
async fn status(State(_app): State<AppState>) -> impl IntoApiResponse {
    Json(())
}

#[rovo(state = AppState)]
async fn snapshot() -> impl IntoApiResponse {
    Json(())
}

pub fn witness() -> (Router<()>, Router<AppState>) {
    (
        Router::new().route("/health", get(health)),
        Router::new()
            .route("/status", get(status))
            .route("/snapshot", get(snapshot)),
    )
}
