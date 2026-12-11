use acton_reactive::prelude::{acton_actor, acton_main, acton_message};

#[acton_message(ipc)]
#[derive(Clone)]
pub struct Message {
    pub count: u32,
}

#[acton_actor(no_default)]
pub struct ActorState(pub u32);

impl Default for ActorState {
    fn default() -> Self {
        Self(1)
    }
}

#[acton_main(worker_threads = 3)]
pub async fn main() -> u32 {
    async { 1 }.await
}

pub mod single_thread {
    #[acton_reactive::prelude::acton_main(flavor = "current_thread")]
    pub async fn main() {}
}
