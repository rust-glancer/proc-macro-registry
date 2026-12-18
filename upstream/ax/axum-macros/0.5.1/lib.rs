#![allow(dead_code)]

use axum::{
    debug_handler as check_handler,
    extract::{FromRef as ExtractFromRef, State},
};

#[derive(Clone)]
struct AuthToken(String);

#[derive(Clone)]
struct Pool;

#[derive(Clone)]
struct Secret;

#[derive(Clone, ExtractFromRef)]
struct AppState {
    auth: AuthToken,
    #[from_ref()]
    pool: Pool,
    #[from_ref(skip)]
    secret: Secret,
}

#[derive(axum_macros::FromRef)]
struct TupleState(Pool, &'static str, #[from_ref(skip)] String);

fn extract_tuple_state(state: &TupleState) -> (Pool, &'static str) {
    (
        ExtractFromRef::from_ref(state),
        ExtractFromRef::from_ref(state),
    )
}

#[check_handler(state = crate::AppState,)]
async fn handler(State(auth): State<AuthToken>, State(_pool): State<Pool>) -> String {
    auth.0
}

#[axum_macros::debug_handler]
async fn default_handler() {}

#[cfg(feature = "check-negative")]
fn skipped_fields_have_no_conversion(state: &AppState) {
    let _ = <Secret as ExtractFromRef<AppState>>::from_ref(state); // expected-error E0277
}

#[derive(axum::extract::FromRequest)]
struct BodyExtractor(axum::body::Bytes);

#[derive(axum::extract::FromRequestParts)]
#[from_request(state(AppState), rejection(core::convert::Infallible))]
struct ExplicitState(State<AppState>);

#[derive(axum::extract::FromRequestParts)]
struct InferredState {
    state: State<AppState>,
}

#[axum::debug_middleware(state = AppState)]
async fn middleware(
    State(_): State<AppState>,
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    next.run(request).await
}

use axum_extra::routing::TypedPath;

#[derive(TypedPath)]
#[typed_path("/health")]
struct Health;

#[derive(serde::Deserialize, TypedPath)]
#[typed_path("/users/{id}", rejection(axum::extract::rejection::PathRejection))]
struct UserRoute {
    id: u64,
}

fn paths() -> (&'static str, &'static str) {
    (Health::PATH, UserRoute::PATH)
}

#[derive(serde::Deserialize, axum::extract::FromRequest)]
#[from_request(via(axum::Json))]
struct JsonPayload {
    value: u64,
}

#[derive(serde::Deserialize, axum::extract::FromRequestParts)]
#[from_request(
    via(axum::extract::Query),
    rejection(axum::extract::rejection::QueryRejection),
    state(AppState)
)]
struct Pagination {
    page: u64,
}

fn json_extractor<T: axum::extract::FromRequest<(), Rejection = axum::response::Response>>() {}
const _: fn() = json_extractor::<JsonPayload>;

fn query_extractor<
    T: axum::extract::FromRequestParts<AppState, Rejection = axum::extract::rejection::QueryRejection>,
>() {
}
const _: fn() = query_extractor::<Pagination>;

#[derive(axum::extract::FromRequest)]
struct Request {
    #[from_request(via(State))]
    state: AppState,
    #[from_request(via(axum::Json))]
    body: JsonPayload,
}

#[derive(axum::extract::FromRequest)]
#[from_request(via(axum::Json))]
struct JsonBody<T>(T);

#[derive(Clone, axum::extract::FromRequest)]
#[from_request(via(State))]
struct SharedState;

#[derive(Clone, axum::extract::FromRequestParts)]
#[from_request(via(State))]
enum Mode {
    Read,
    Write,
}

fn app_extractor<T: axum::extract::FromRequest<AppState, Rejection = axum::response::Response>>() {}
fn mode_extractor<
    T: axum::extract::FromRequestParts<Mode, Rejection = axum::response::Response>,
>() {
}
const _: fn() = app_extractor::<Request>;
const _: fn() = json_extractor::<JsonBody<JsonPayload>>;
const _: fn() = mode_extractor::<Mode>;

fn extract(
    state: &AppState,
    request: axum::extract::Request,
    parts: &mut axum::http::request::Parts,
) {
    use axum::extract::{FromRequest, FromRequestParts};

    drop(Request::from_request(request, state));
    drop(Mode::from_request_parts(parts, &Mode::Read));
}
