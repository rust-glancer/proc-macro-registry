#[derive(rweb::Schema)]
pub struct Record {
    pub text: String,
}

#[rweb::get("/get")]
pub fn get() -> String {
    "get".to_owned()
}

#[rweb::post("/post")]
pub fn post() -> String {
    "post".to_owned()
}

#[rweb::put("/put")]
pub fn put() -> String {
    "put".to_owned()
}

#[rweb::patch("/patch")]
pub fn patch() -> String {
    "patch".to_owned()
}

#[rweb::delete("/delete")]
pub fn delete() -> String {
    "delete".to_owned()
}

#[rweb::head("/head")]
pub fn head() -> String {
    "head".to_owned()
}

#[rweb::options("/options")]
pub fn options() -> String {
    "options".to_owned()
}

#[rweb::router("/api", services(get, post, put, patch, delete, head, options))]
pub fn routes() {}
