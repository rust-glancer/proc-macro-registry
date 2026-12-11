#[derive(derive_builder::Builder, builder_derive_more::IntoBuilder)]
pub struct Service {
    pub url: String,
    pub port: u32,
}

pub fn configure(service: Service) -> ServiceBuilder {
    service.configure()
}
