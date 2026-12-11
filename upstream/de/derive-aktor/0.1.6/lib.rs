use async_trait::async_trait;
use derive_aktor::derive_actor;
use futures::{
    channel::mpsc::{channel, Sender},
    SinkExt,
};

pub struct Counter {
    value: u32,
    self_actor: Option<CounterActor>,
}

#[derive_actor]
impl Counter {
    pub fn increase(&mut self, delta: u32) {
        self.value += delta;
    }

    pub fn ping(&self) {}
}
