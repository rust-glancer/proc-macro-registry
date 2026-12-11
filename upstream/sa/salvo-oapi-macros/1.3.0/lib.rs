#[derive(salvo::oapi::ToSchema)]
pub struct Entry {
    pub value: String,
}

#[derive(serde::Deserialize, salvo::oapi::ToParameters)]
pub struct Search {
    pub page: u32,
}

#[derive(salvo::oapi::ToResponse)]
#[salvo(response(description = "Found"))]
pub struct Found {
    pub value: String,
}

#[derive(salvo::oapi::ToResponses)]
pub enum Outcome {
    #[salvo(response(status_code = 200))]
    Ok,
    #[salvo(response(status_code = 404))]
    Missing,
}

#[salvo::oapi::endpoint(tags("health"))]
pub async fn status() -> String {
    "ok".to_owned()
}
