use saps::axum::Router;
use saps_frontend_macro::mount_frontend;

pub fn router() -> Router {
    let app = Router::new();
    mount_frontend!("assets", app, 20);
    app
}
