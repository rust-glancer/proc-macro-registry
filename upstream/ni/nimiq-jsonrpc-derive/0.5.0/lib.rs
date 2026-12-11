#[nimiq_jsonrpc_derive::proxy(name = "Caller")]
#[async_trait::async_trait]
pub trait Api {
    type Error;

    async fn sample(&self, value: u32) -> Result<bool, Self::Error>;
}

pub struct Service;

#[nimiq_jsonrpc_derive::service]
impl Service {
    pub async fn sample(&self, value: u32) -> Result<bool, nimiq_jsonrpc_core::Error> {
        Ok(value != 0)
    }
}
