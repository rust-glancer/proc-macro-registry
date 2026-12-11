use std::sync::Arc;

#[derive(modkit::ExpandVars)]
pub struct Config {
    #[expand_vars]
    pub endpoint: String,
}

#[derive(Default)]
#[modkit::module(name = "sample")]
pub struct Sample;

#[modkit::async_trait]
impl modkit::Module for Sample {
    async fn init(&self, _ctx: &modkit::ModuleCtx) -> modkit::Result<()> {
        Ok(())
    }
}

pub struct Worker;

#[modkit::lifecycle(method = "execute", stop_timeout = "30s")]
impl Worker {
    async fn execute(
        self: Arc<Self>,
        _cancel: tokio_util::sync::CancellationToken,
    ) -> anyhow::Result<()> {
        Ok(())
    }
}

#[cf_modkit_macros::domain_model]
#[derive(Clone)]
pub enum State<T>
where
    T: Clone,
{
    Waiting,
    Complete(T),
}

pub fn completed() -> impl modkit::domain::DomainModel {
    State::Complete(42_u32)
}
