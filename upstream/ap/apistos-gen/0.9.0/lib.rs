#[derive(schemars::JsonSchema, apistos::ApiComponent)]
pub struct Item {
    pub id: u32,
}

#[derive(schemars::JsonSchema, apistos::ApiHeader)]
#[openapi_header(name = "X-Organization-Slug", required = true)]
pub struct Organization(pub String);

#[derive(schemars::JsonSchema, apistos::ApiCookie)]
#[openapi_cookie(name = "current_view")]
pub struct CurrentView(pub String);

#[derive(apistos::ApiErrorComponent)]
#[openapi_error(status(code = 404, description = "Item missing"))]
pub struct Missing;

#[apistos::api_operation(skip)]
pub async fn root() -> actix_web::HttpResponse {
    actix_web::HttpResponse::Ok().finish()
}
