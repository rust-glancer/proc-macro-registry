use salvo::{Handler, Request, Router, handler};
use salvo_macros::Extractible;
use serde::Deserialize;

#[handler]
pub async fn greet(req: &mut Request) -> String {
    req.uri().to_string()
}

struct Health;

#[salvo_macros::handler]
impl Health {
    fn handle() -> &'static str {
        "ok"
    }
}

#[derive(Deserialize, Extractible)]
#[salvo(extract(default_source(from = "query"), rename_all = "camelCase"))]
pub struct Search {
    #[salvo(extract(source(from = "param", parse = "smart"), alias = "id"))]
    pub user_id: u64,
}

pub fn routes() -> Router {
    fn accepts_handler<H: Handler>(handler: H) -> H {
        handler
    }

    let _ = <Search as salvo::extract::Extractible<'_>>::metadata();
    Router::new()
        .get(accepts_handler(greet))
        .push(Router::with_path("health").get(Health))
}

pub struct AsyncHealth;

#[salvo_macros::handler]
impl AsyncHealth {
    pub async fn handle(&self, req: &mut Request) -> String {
        req.uri().to_string()
    }
}

pub fn async_health_route() -> Router {
    Router::new().get(AsyncHealth)
}
