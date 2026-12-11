use rs_web_host::{get, post};

pub struct Route {
    pub method: String,
    pub path: String,
    pub handler: fn() -> String,
    pub has_body: bool,
}

inventory::collect!(Route);

#[get("/info")]
pub fn info() -> String {
    "Information".into()
}

#[post("/create")]
pub fn create() -> String {
    "Created".into()
}
