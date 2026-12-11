#![allow(dead_code)]

use utoipa::{
    IntoParams, IntoResponses, OpenApi, Path, ToResponse, ToSchema,
    openapi::{
        RefOr,
        schema::{Object, Schema},
    },
};

type PetId = u64;

fn label_schema() -> RefOr<Schema> {
    Object::new().into()
}

#[derive(ToSchema)]
struct Pet {
    #[schema(value_type = PetId)]
    id: String,
    #[schema(schema_with = label_schema)]
    label: String,
}

#[derive(IntoParams)]
struct Search {
    #[param(value_type = PetId)]
    id: String,
}

#[derive(IntoParams)]
#[into_params(names("id", "limit"))]
struct SearchTuple(#[param(value_type = PetId)] String, u32);

#[derive(ToResponse)]
struct Empty;

#[derive(IntoResponses)]
enum SearchResult {
    #[response(status = 200)]
    Found,
    #[response(status = 404)]
    Missing,
}

const CREATE_ID: &str = "create";
const PETS: &str = "/animals";

#[utoipa::path(
    post,
    path = PETS,
    request_body(content = inline(Pet), description = "Pet"),
    operation_id = CREATE_ID
)]
fn create() {}

#[derive(OpenApi)]
#[openapi(paths(create), components(schemas(Pet), responses(Empty)), modifiers(&Change))]
struct Docs;

#[derive(OpenApi)]
#[openapi(nest((path = PETS, api = Docs)))]
struct RootDocs;

struct Change;

impl utoipa::Modify for Change {
    fn modify(&self, _: &mut utoipa::openapi::OpenApi) {}
}

struct Endpoint;

#[utoipa::path(get, path = "/animals", impl_for = Endpoint)]
fn list() {}

fn read_outputs() {
    let _: RefOr<Schema> = utoipa::schema!(#[inline] Vec<Pet>);
    let _: RefOr<Schema> = utoipa_gen::schema!(Option<Pet>);
    let _ = Search::into_params(|| None);
    let _ = SearchTuple::into_params(|| None);
    let _ = SearchResult::responses();
    let _ = Empty::response();
    let _ = RootDocs::openapi();
    let _ = __path_create::path();
    let _ = Endpoint::path();
}
