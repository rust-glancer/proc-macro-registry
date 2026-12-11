use actix::prelude::*;
use actix_telepathy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(RemoteMessage, Serialize, Deserialize)]
pub struct Event {
    value: u32,
}

#[derive(RemoteActor)]
#[remote_messages(Event)]
pub struct Worker;

impl Actor for Worker {
    type Context = Context<Self>;
}

impl Handler<Event> for Worker {
    type Result = ();

    fn handle(&mut self, event: Event, _ctx: &mut Self::Context) {
        let _ = event.value;
    }
}
