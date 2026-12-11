use acktor::codec::{Decode, Encode};
use acktor::{
    Actor, Context, Handler, Message, MessageId, MessageResponse, RemoteAddressable, StableId,
    remote,
};
use serde::{Deserialize, Serialize};

#[derive(MessageResponse, Decode, Encode, Deserialize, Serialize, StableId)]
#[codec(serde_json)]
pub struct Reply(pub u32);

#[derive(Message, MessageId, Decode, Encode, Deserialize, Serialize)]
#[result_type(Reply)]
#[custom_id(7)]
#[codec(serde_json)]
pub struct Request(pub u32);

#[derive(RemoteAddressable)]
#[message(Request)]
pub struct Worker;

#[remote]
impl Actor for Worker {
    type Context = Context<Self>;
    type Error = anyhow::Error;
}

impl Handler<Request> for Worker {
    type Result = Reply;

    async fn handle(&mut self, request: Request, _context: &mut Self::Context) -> Self::Result {
        Reply(request.0)
    }
}

pub fn check(request: &Request) -> Result<acktor::bytes::Bytes, acktor::error::EncodeError> {
    request.encode_to_bytes(None)
}
