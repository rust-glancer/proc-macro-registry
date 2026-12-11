use actix_web::{App, get, post, route, routes};

#[get("/entries")]
pub async fn entries() -> &'static str {
    "all"
}

#[route("/entry", method = "GET", method = "POST")]
pub async fn entry() -> &'static str {
    "entry"
}

#[routes]
#[get("/read")]
#[post("/write")]
pub async fn notify() -> &'static str {
    "ok"
}

#[actix_web::main]
pub async fn setup() {
    let _ = App::new().service(entries).service(entry).service(notify);
}
