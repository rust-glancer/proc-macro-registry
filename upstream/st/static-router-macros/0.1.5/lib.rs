static_router::static_router!(assets, "assets");

pub fn router() -> static_router::__private::axum::Router {
    assets()
}
