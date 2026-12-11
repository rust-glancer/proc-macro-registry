use signalrs_derive::HubArgument;

#[derive(Debug, serde::Serialize, HubArgument)]
pub struct Ping {
    pub id: u64,
}
