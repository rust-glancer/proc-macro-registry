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

#[derive(Clone, laravel::auth::Authenticatable, laravel::auth::MustVerifyEmail)]
struct User {
    #[auth(id)]
    key: u64,
    #[auth(email)]
    address: String,
    #[auth(email_verified_at)]
    verified: bool,
    password: Option<laravel::hash::PasswordHash>,
    remember_token: Option<laravel::auth::RememberToken>,
}

#[test]
fn authentication_signatures() {
    use laravel::auth::{Authenticatable, MustVerifyEmail};

    let _: fn(&User) -> u64 = User::auth_id;
    let _: fn(&User) -> &str = User::email_for_verification;
}

pub struct Maintenance;

#[laravel::http::middleware]
pub async fn maintenance(
    _state: laravel::container::Inject<Maintenance>,
    request: laravel::http::Request,
    next: laravel::http::Next,
    public: bool,
) -> laravel::Result<Response> {
    let _ = public;
    Ok(next.run(request).await)
}

const _: fn(bool) -> maintenance = maintenance;
