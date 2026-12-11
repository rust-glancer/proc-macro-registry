use toolkit::{ExpandVars, domain_model};
use toolkit_macros::{api_dto, temporary};

#[derive(ExpandVars)]
pub struct Config {
    #[expand_vars]
    pub endpoint: Option<String>,
}

#[domain_model]
pub enum Status {
    Idle,
    Active,
}

#[api_dto(request, response)]
pub struct Record {
    pub id: u32,
}

#[temporary(reason = "Replace once ready", tracking = "demo#12")]
pub fn temporary_service() {}

pub struct Worker;

#[toolkit::lifecycle(method = "run")]
impl Worker {
    async fn run(&self, _cancel: tokio_util::sync::CancellationToken) -> anyhow::Result<()> {
        Ok(())
    }
}

pub fn worker_gear() -> toolkit::lifecycle::WithLifecycle<Worker> {
    Worker.into_gear()
}
