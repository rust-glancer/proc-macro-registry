#[utoipauto::utoipauto(paths = "./lib.rs", exclude = ["**/*_test.rs"])]
#[derive(utoipa::OpenApi)]
pub struct Api;

#[utoipa::path(get, path = "/status", responses((status = 200)))]
pub fn status() {}
