use ic_event_hub::types::IEventFilter;
use ic_event_hub_macros::Event;

#[derive(Event)]
pub struct Update {
    #[topic]
    pub account: u64,
    pub body: String,
    #[topic]
    pub channel: String,
}

pub fn account_filter(account: u64) -> impl IEventFilter {
    UpdateFilter {
        account: Some(account),
        channel: None,
    }
}
