use rocket::get;
use rocket_okapi::{openapi, openapi_routes, settings::OpenApiSettings};
use rocket_okapi_codegen::{OpenApiFromRequest, openapi_spec};

#[derive(OpenApiFromRequest)]
pub struct CurrentUser;

#[openapi(tag = "Health")]
#[get("/health")]
pub fn health() -> String {
    "ok".to_owned()
}

pub fn routes(settings: &OpenApiSettings) -> Vec<rocket::Route> {
    let spec = openapi_spec![crate::health](settings);
    openapi_routes![health](Some(spec), settings)
}
