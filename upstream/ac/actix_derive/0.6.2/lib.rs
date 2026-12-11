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
