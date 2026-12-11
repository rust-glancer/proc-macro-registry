#[actix_web_grants::protect("READER")]
pub async fn actix_dashboard() -> &'static str {
    "dashboard"
}

#[rocket_grants::protect(any("READER", "EDITOR"))]
pub async fn rocket_dashboard() -> &'static str {
    "dashboard"
}
