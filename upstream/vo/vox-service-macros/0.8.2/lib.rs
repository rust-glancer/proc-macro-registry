#[vox::service]
pub trait Clock {
    async fn now(&self) -> u64;
    async fn advance(&self, seconds: u64) -> u64;
}

pub async fn client_now(client: &ClockClient) -> Result<u64, vox::VoxError> {
    client.now().await
}

pub const CLOCK_SERVICE: &str = <ClockClient as vox::FromVoxSession>::SERVICE_NAME;
