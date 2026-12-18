#[tarpc::derive_serde]
pub struct Event {
    pub key: u64,
}

#[tarpc::service]
pub trait Calculate {
    async fn add(a: i32, b: i32) -> i32;
    async fn ping();
}

pub struct Server;

impl Calculate for Server {
    async fn add(self, _: tarpc::context::Context, a: i32, b: i32) -> i32 {
        a + b
    }

    async fn ping(self, _: tarpc::context::Context) {}
}

pub fn serve_calculator() -> ServeCalculate<Server> {
    Server.serve()
}

pub async fn total(
    client: &CalculateClient,
    ctx: tarpc::context::Context,
) -> Result<i32, tarpc::client::RpcError> {
    client.add(ctx, 1, 2).await
}

pub fn check_serve<S>(_: S)
where
    S: tarpc::server::Serve<Req = CalculateRequest, Resp = CalculateResponse>,
{
}

pub fn check_client() {
    check_serve(Server.serve());
    let (transport, _) = tarpc::transport::channel::unbounded();
    let _: CalculateClient = CalculateClient::new(Default::default(), transport).client;
}

#[tarpc::service(derive = [Clone, PartialEq])]
pub trait Store {
    async fn fetch(key: String) -> u32;
}

pub fn copy_request(request: &StoreRequest) -> StoreRequest {
    request.clone()
}
