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
