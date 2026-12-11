use nexus_rpc::{NexusOperation, service};

pub struct Request;
pub struct Reply;
pub struct Count;
pub struct Total;

#[service(name = "echo-service")]
pub trait Echo {
    #[nexus_rpc::operation(name = "echo-v2")]
    fn echo(input: Request) -> Reply;
    fn count(input: Count) -> Total;
}

pub fn echo() -> impl NexusOperation<Input = Request, Output = Reply> {
    Echo::echo
}
