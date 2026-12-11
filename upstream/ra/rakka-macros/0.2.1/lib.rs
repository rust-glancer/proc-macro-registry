use rakka_core::prelude::Context;
use rakka_macros::{Actor, Receive, actor_msg, props};

#[actor_msg]
pub enum Message {
    Tick,
}

#[derive(Actor)]
#[msg(Message)]
pub struct Counter;

impl Counter {
    async fn handle_msg(&mut self, _ctx: &mut Context<Self>, _message: Message) {}
}

#[derive(Receive)]
#[msg(Message)]
#[receive(unit_variants(Tick))]
pub struct Receiver;

impl Receiver {
    async fn on_tick(&mut self, _ctx: &mut Context<Self>) {}
}

pub fn props_for_counter() -> rakka_core::actor::Props<Counter> {
    props!(Counter)
}
