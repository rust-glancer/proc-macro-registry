#![allow(dead_code)]

use rocket::{
    UriDisplayPath, UriDisplayQuery, catch, catchers,
    form::{FromForm, FromFormField},
    http::uri::fmt::{FromUriParam, Path, Query, UriDisplay},
    response::Responder,
    routes, uri,
};

#[derive(FromFormField)]
enum Sort {
    #[field(value = "ascending")]
    Asc,
    Desc,
}

#[derive(FromForm)]
struct Filters {
    #[field(name = "limit", default = 20)]
    page_size: u32,
}

#[derive(Responder)]
#[response(status = 202, content_type = "plain")]
struct Accepted(String, #[response(ignore)] u64);

#[derive(UriDisplayPath)]
struct ItemId(u32);

#[derive(UriDisplayQuery)]
enum Mode {
    #[field(value = "compact")]
    Compact,
    Page {
        index: u32,
    },
}

fn check_traits() {
    fn form<T: for<'r> FromForm<'r>>() {}
    fn field<T: for<'r> FromFormField<'r>>() {}
    fn response<T: for<'r> Responder<'r, 'static>>() {}
    fn path<T: UriDisplay<Path> + FromUriParam<Path, T>>() {}
    fn query<T: UriDisplay<Query> + FromUriParam<Query, T>>() {}

    form::<Filters>();
    field::<Sort>();
    response::<Accepted>();
    path::<ItemId>();
    query::<Mode>();
}

#[rocket::get("/items/<id>", rank = 2, format = "plain")]
fn show(id: u32) -> String {
    id.to_string()
}

#[rocket::post("/items", data = "<source>")]
fn add(source: String) -> String {
    source
}

#[rocket::route(PUT, uri = "/items")]
fn replace() {}

#[rocket::put("/another")]
fn put() {}

#[rocket::delete("/items")]
fn clear() {}

#[rocket::head("/items")]
fn head() {}

#[rocket_codegen::patch("/items")]
fn patch() {}

#[rocket::options("/items")]
fn options() {}

#[catch(404)]
fn missing() -> &'static str {
    "missing"
}

fn collect_routes(id: u32) -> (Vec<rocket::Route>, Vec<rocket::Catcher>) {
    let _ = uri!(show(id = id));
    let _ = uri!(show(id));
    let base = uri!("https://example.com");
    let suffix = uri!("#details");
    let _ = uri!(base, show(id = id), suffix);
    let _ = uri!("/api", replace);
    let _ = show {}.into_route();
    let _ = missing {}.into_catcher();
    (
        routes![show, add, replace, put, clear, head, patch, options],
        catchers![missing],
    )
}

mod entry {
    #[rocket::main]
    async fn main() -> usize {
        std::future::ready(3).await
    }

    fn check() -> usize {
        main()
    }
}

mod launch {
    #[rocket::launch]
    fn rocket() -> _ {
        rocket::build()
    }

    fn check() -> rocket::Rocket<rocket::Build> {
        rocket()
    }
}

#[rocket::async_test]
async fn async_test() {
    std::future::ready(()).await;
}
