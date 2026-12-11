#![cfg(test)]

#[laravel::input]
struct AddComment {
    body: String,
}

#[laravel::query]
struct Search {
    #[default]
    term: String,
    #[default = page_size()]
    size: u32,
}

fn page_size() -> u32 {
    25
}

#[test]
fn input_and_query_derive_the_public_traits() {
    fn validate<T: laravel::validation::Validate>() {}
    fn query<T: laravel::http::QueryInput>() {}
    validate::<AddComment>();
    validate::<Search>();
    query::<Search>();
    assert_eq!(Search::__laravel_default_size(), 25);
}

use laravel::http::{Next, Request, Response};

#[laravel::http::middleware]
async fn audit(request: Request, next: Next) -> Response {
    next.run(request).await
}

#[laravel::http::middleware]
pub async fn limit(request: Request, next: Next, permits: u16, label: String) -> Response {
    let _ = (permits, label);
    next.run(request).await
}

#[test]
fn middleware_constructor_keeps_parameter_types() {
    fn accepts(value: impl laravel::http::Middleware) {
        let _ = value;
    }

    accepts(audit);
    accepts(limit(1u16, String::from("public")));
}
