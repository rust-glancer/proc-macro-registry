use toy_rpc_macros_ha421::Topic;

#[derive(serde::Serialize, serde::Deserialize)]
pub struct Payload(pub String);

#[derive(Topic)]
#[topic(rename = "events", item = Payload)]
pub struct Event;
