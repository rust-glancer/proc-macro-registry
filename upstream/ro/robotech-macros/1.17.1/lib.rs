pub mod web {
    pub mod ctrl {
        pub mod health_ctrl {
            #[utoipa::path(get, path = "/status", responses((status = 200, description = "Ready")))]
            pub fn status() {}
        }
    }
}

use robotech::macros::api_doc;

#[api_doc(status)]
pub struct HealthApiDoc;

pub fn document() -> utoipa::openapi::OpenApi {
    <HealthApiDoc as utoipa::OpenApi>::openapi()
}
