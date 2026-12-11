use anthill_di::DependencyContext;
use anthill_di_derive::constructor;

pub struct Backend;

pub const RETRIES: u8 = 3;

#[derive(constructor)]
pub struct Service {
    #[resolve_by_component(Backend)]
    pub backend: Backend,
    #[custom_resolve(value = "crate::RETRIES")]
    pub retries: u8,
    #[ioc_context]
    pub context: DependencyContext,
}
