use grpc_macros::grpc_service;

pub struct Ping;
pub struct Pong;
pub struct Topic;
pub struct Event;

#[grpc_service(package = "demo.v1")]
pub trait Echo {
    fn echo(req: Ping) -> Pong;
}

#[grpc_service]
pub trait Watch {
    #[server_streaming]
    fn watch(req: Topic) -> Event;
}

pub fn echo(
    handler: &mut impl Echo,
    request: grpc_core::Request<Ping>,
) -> Result<grpc_core::Response<Pong>, grpc_core::status::Status> {
    handler.echo(request)
}

pub fn watch(
    handler: &mut impl Watch,
    request: grpc_core::Request<Topic>,
) -> Result<grpc_core::Response<Vec<Event>>, grpc_core::status::Status> {
    handler.watch(request)
}
