use rust_dix::{IServiceResolver, Inject, RdiError, ServiceProvider, inject, module};
use std::sync::Arc;

#[derive(Default)]
pub struct Storage;

#[derive(Inject)]
pub struct Client {
    #[inject]
    pub storage: Arc<Storage>,
}

#[inject(singleton)]
pub struct Cache;

#[module]
pub mod services {
    rust_dix::register!(singleton: super::Storage);
}

pub fn provider() -> Result<Arc<ServiceProvider>, RdiError> {
    services::__rdi_build_provider_services()
}

pub fn client(resolver: &dyn IServiceResolver) -> Result<Arc<Client>, RdiError> {
    __rdi_try_construct_Client(resolver)
}
