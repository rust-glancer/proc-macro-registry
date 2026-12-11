use wasm_workers_rs::http::{Request, Response};
use wkr::worker;

#[worker]
fn run(_: Request<String>) -> Result<Response<String>, wasm_workers_rs::http::Error> {
    Response::builder().body("ready".to_owned())
}
