use impl_service::{middleware, service};

pub struct Request;
pub struct Response;

pub trait Future {
    type Item;
    type Error;
}

impl Future for Request {
    type Item = Request;
    type Error = Response;
}

impl Future for Response {
    type Item = Response;
    type Error = Response;
}

pub trait ArcService {
    fn call(&self, value: Response) -> Box<dyn Future<Item = Response, Error = Response> + Send>;
}

pub trait MiddleWare<T> {
    fn call(&self, value: T) -> Box<dyn Future<Item = T, Error = Response> + Send>;
}

macro_rules! async_block {
    ($($statement:tt)*) => {{
        $($statement)*
    }};
}

#[service]
fn Show(response: Response) -> Response {
    response
}

#[middleware(Response)]
fn Stay(response: Response) -> Response {
    response
}

#[middleware("Request")]
fn Inspect(request: Request) -> Request {
    request
}
