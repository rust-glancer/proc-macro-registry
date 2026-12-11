#![feature(decl_macro, proc_macro_hygiene)]

use df_rocket_okapi::{openapi, routes_and_spec_with_openapi, routes_with_openapi};
use rocket::get;

const APPLICATION_NAME: &str = "Witness";
const APPLICATION_DESCRIPTION: &str = "Registry witness";
const APPLICATION_LICENSE: &str = "MIT";
const APPLICATION_LICENSE_URL: &str = "https://spdx.org/licenses/MIT.html";
const APPLICATION_DOCS_NAME: &str = "Witness documentation";
const APPLICATION_DOCS_URL: &str = "https://example.com/docs";

#[openapi]
#[get("/status")]
fn status() -> String {
    String::from("ready")
}

pub fn routes() -> Vec<rocket::Route> {
    routes_with_openapi![status]
}

pub fn spec_and_routes() -> (okapi::openapi3::OpenApi, Vec<rocket::Route>) {
    routes_and_spec_with_openapi![status]
}
