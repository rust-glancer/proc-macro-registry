use ruststream::{
    Deserialized, FromRef, InMessages, MessageInfo, OutMessages, OutSlot, Outgoing, Serialized,
};
use ruststream::{RustStream, memory::MemoryBroker, runtime::AppInfo};
use serde::{Deserialize, Serialize};

#[ruststream::app(flavor = "current_thread")]
fn build() -> RustStream {
    RustStream::new(AppInfo::new("events", "0.1.0")).with_broker(MemoryBroker::new(), |_| {})
}

#[derive(FromRef)]
pub struct AppState {
    pub workers: u32,
    #[from_ref(skip)]
    pub cached: bool,
}

/// A raw incoming frame.
#[derive(MessageInfo, Deserialized)]
pub struct InputFrame<'a>(pub &'a [u8]);

#[derive(MessageInfo, Deserialize)]
pub struct Started {
    pub id: u64,
}

#[derive(MessageInfo, Deserialize)]
pub struct Finished {
    pub id: u64,
}

#[derive(InMessages)]
pub enum Incoming {
    Started(Started),
    Finished(Finished),
}

#[derive(Serialized, Outgoing)]
pub struct Response(pub Vec<u8>);

#[derive(Outgoing, Serialize)]
pub struct Receipt {
    pub id: u64,
}

#[derive(OutMessages)]
pub enum Notifications {
    Response(Response),
    Receipt(Receipt),
}

#[derive(OutSlot)]
#[publishes(Response, Receipt)]
pub struct Notify;

#[ruststream::subscriber("started")]
pub async fn on_started(message: &Started) -> ruststream::runtime::HandlerOutcome {
    let _ = message.id;
    ruststream::runtime::HandlerOutcome::ack()
}

pub fn registered_handler() -> impl ruststream::runtime::Declared {
    on_started
}
