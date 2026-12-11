use piying::message::{Context, Message};

#[derive(piying::Actor, piying::RemoteActor)]
#[actor(name = "Store")]
#[remote_actor(id = "store")]
pub struct Store;

#[derive(piying::Reply)]
pub struct Count(pub u32);

#[piying::messages]
impl Store {
    #[message]
    pub fn add(&mut self, count: u32) -> u32 {
        count + 1
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Read;

#[piying::remote_message("read")]
impl Message<Read> for Store {
    type Reply = u32;

    async fn handle(&mut self, _: Read, _: &mut Context<Self, Self::Reply>) -> Self::Reply {
        2
    }
}
