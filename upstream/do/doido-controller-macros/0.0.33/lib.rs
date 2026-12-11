use doido_controller::Context;
use doido_controller::axum::response::{IntoResponse, Response};

#[doido_controller::helper]
pub struct ItemsHelper;

pub struct Items;

#[doido_controller::controller]
impl Items {
    async fn show(ctx: &mut Context) -> Response {
        "items".into_response()
    }
}

pub fn router() -> doido_controller::axum::Router {
    doido_controller::routes! {
        get!("/items", Items::show);
    }
}
