#[rabbitmesh_macros::service_definition]
pub struct Catalog;

#[rabbitmesh_macros::service_impl]
impl Catalog {}

#[rabbitmesh_macros::service_method("GET /catalog")]
pub async fn catalog() {}
