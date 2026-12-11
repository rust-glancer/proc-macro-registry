use kynos_macros::{PathParams, Provider, QueryParams, Schema, Tag, get, operation, path};

#[derive(Tag)]
#[tag(name = "health", description = "Operational health")]
pub struct Health;

#[get("/health", operation_id = "health-check", tag = Health)]
pub async fn health() -> &'static str {
    "ok"
}

#[operation(method = "GET", path = "/ready")]
pub async fn ready() -> &'static str {
    "ready"
}

#[derive(Provider)]
pub struct Dependencies {
    pub label: String,
    #[provide(skip)]
    pub debug: bool,
}

#[derive(PathParams)]
pub struct Variables {
    #[param(rename = "userId")]
    pub id: u64,
}

#[derive(QueryParams, Schema)]
pub struct Search {
    pub q: Option<String>,
}

pub fn template() -> kynos::openapi::PathTemplate {
    path!("/users/{id}")
}

pub fn uri() -> kynos::http::Uri {
    health::relative_uri()
}

#[kynos_macros::post("/post")]
pub async fn test_post() -> &'static str {
    "post"
}

#[kynos_macros::put("/put")]
pub async fn test_put() -> &'static str {
    "put"
}

#[kynos_macros::patch("/patch")]
pub async fn test_patch() -> &'static str {
    "patch"
}

#[kynos_macros::delete("/delete")]
pub async fn test_delete() -> &'static str {
    "delete"
}

#[kynos_macros::head("/head")]
pub async fn test_head() -> &'static str {
    "head"
}

#[kynos_macros::options("/options")]
pub async fn test_options() -> &'static str {
    "options"
}

#[kynos_macros::trace("/trace")]
pub async fn test_trace() -> &'static str {
    "trace"
}

pub fn mounted() {
    let _router = kynos::router::Router::<()>::new().mount(kynos::routes![health, ready]);
}
