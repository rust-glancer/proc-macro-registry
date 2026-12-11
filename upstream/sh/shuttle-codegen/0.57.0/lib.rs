use std::net::SocketAddr;

struct Demo;

#[shuttle_runtime::async_trait]
impl shuttle_runtime::Service for Demo {
    async fn bind(self, _address: SocketAddr) -> Result<(), shuttle_runtime::Error> {
        Ok(())
    }
}

#[shuttle_runtime::main]
async fn app(
    #[shuttle_runtime::Metadata] _metadata: shuttle_runtime::DeploymentMetadata,
) -> Result<impl shuttle_runtime::Service, shuttle_runtime::Error> {
    Ok(Demo)
}
