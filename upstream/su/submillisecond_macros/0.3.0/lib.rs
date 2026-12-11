use submillisecond::{router, static_router, NamedParam, Router};

#[derive(NamedParam)]
pub struct Params {
    #[param(name = "id")]
    pub user: u32,
}

pub fn home() -> &'static str {
    "home"
}

pub fn app() -> Router {
    router! {
        GET "/" => home
    }
}

pub fn static_files() -> fn(submillisecond::RequestContext) -> submillisecond::response::Response {
    static_router!("./static")
}
