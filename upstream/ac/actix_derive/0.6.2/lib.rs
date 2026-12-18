#![allow(dead_code)]

use actix::{Actor, Context, Handler, Message, MessageResponse};

#[derive(Message)]
#[rtype(result = crate::Reply)]
struct Get;

#[derive(MessageResponse)]
struct Reply;

#[derive(Message)]
#[rtype(bool)]
struct Generic<T>(T);

#[derive(actix_derive::Message)]
#[rtype(result = "()")]
struct Done;

struct A;

impl Actor for A {
    type Context = Context<Self>;
}

impl Handler<Get> for A {
    type Result = Reply;

    fn handle(&mut self, _: Get, _: &mut Self::Context) -> Self::Result {
        Reply
    }
}

#[actix::main]
async fn value() -> usize {
    std::future::ready(42).await
}

fn signature() -> usize {
    value()
}

#[actix::test]
async fn work() {
    std::future::ready(()).await;
}

#[derive(MessageResponse)]
struct GenericReply<T: Clone>(T);

#[derive(MessageResponse)]
struct Batch<'a, T: Clone, const N: usize = 4>(&'a [T; N])
where
    T: Send;

struct Fetch;

impl Message for Fetch {
    type Result = Batch<'static, u8>;
}

fn assert_batch_response() {
    fn responds<T: actix::dev::MessageResponse<A, Fetch>>() {}
    responds::<Batch<'static, u8>>();
}
