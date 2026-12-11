mod tokio_event_adapter_runtime {
    use std::{future::Future, pin::Pin};

    type Route = fn(Vec<u8>) -> Pin<Box<dyn Future<Output = ()> + Send>>;

    pub fn insert_into_hashmap(_name: String, _handler: Route) {}
}

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Report {
    pub code: u8,
}

#[nanoservices_utils::subscribe_to_event]
pub async fn receive(_report: Report) {}
