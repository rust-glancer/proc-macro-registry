use taozi::{Actor, Reply, WireSchema};

#[derive(Actor)]
pub struct Worker;

#[derive(Reply)]
pub struct Count(pub u64);

#[derive(WireSchema)]
pub enum Message {
    Count(u64),
    Status { ready: bool },
}
