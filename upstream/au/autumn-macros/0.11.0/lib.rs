use autumn_web::openapi::OpenApiSchema;
use autumn_web::{delete, get, patch, post, put, routes, Route};

#[get("/items", group = "content")]
pub async fn list() -> &'static str {
    "items"
}

#[post("/items")]
async fn create() -> &'static str {
    "created"
}

#[put("/items")]
async fn replace() -> &'static str {
    "replaced"
}

#[patch("/items")]
async fn update() -> &'static str {
    "updated"
}

#[delete("/items")]
async fn remove() -> &'static str {
    "deleted"
}

pub fn app_routes() -> Vec<Route> {
    routes![list, create, replace, update, remove]
}

#[derive(OpenApiSchema)]
pub struct Item {
    pub name: String,
    pub quantity: Option<u32>,
}

#[derive(OpenApiSchema)]
pub enum State {
    Open,
    Closed,
}

pub fn schema() -> autumn_web::reexports::serde_json::Value {
    let _ = State::schema_name();
    Item::schema()
}

fn workers() -> usize {
    2
}

fn prepare(_: &mut autumn_web::reexports::tokio::runtime::Builder) {}

#[autumn_web::main(worker_threads = workers(), configure = prepare)]
async fn main() {
    let _ = list().await;
}

#[autumn_web::static_get("/about", content_type = "text/html")]
pub async fn about() -> &'static str {
    "about"
}

pub fn static_pages() -> Vec<autumn_web::static_gen::StaticRouteMeta> {
    autumn_web::static_routes![about]
}
