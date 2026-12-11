use rossweisse::{route, router};
use windmark::context::RouteContext;
use windmark::response::Response;

#[router]
pub struct Site {
    pub count: u32,
}

#[router]
impl Site {
    #[route(index)]
    pub fn welcome(_context: RouteContext) -> Response {
        Response::success("Welcome")
    }
}
