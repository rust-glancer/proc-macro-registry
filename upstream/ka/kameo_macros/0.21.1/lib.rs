use kameo::message::{Context, Message};

#[derive(kameo::Actor)]
pub struct GenericQueue<T: Send + 'static>(pub T);

#[derive(kameo::Actor, kameo::RemoteActor)]
#[actor(name = "work queue")]
#[remote_actor(id = "workers")]
pub struct Queue(pub usize);

#[derive(kameo::Actor, kameo::RemoteActor)]
pub struct DefaultActor;

#[derive(kameo::Reply)]
pub enum Outcome {
    Ready,
    Waiting,
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Count;

#[kameo::remote_message("queue/count")]
impl Message<Count> for Queue {
    type Reply = usize;

    async fn handle(&mut self, _: Count, _: &mut Context<Self, Self::Reply>) -> usize {
        self.0
    }
}

pub fn actor_names() -> (&'static str, &'static str) {
    (
        <Queue as kameo::actor::Actor>::name(),
        <DefaultActor as kameo::actor::Actor>::name(),
    )
}
