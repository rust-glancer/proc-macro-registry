use coolq_sdk_rust::events::StartEvent;
use cqrs_macro::{listener, main};

#[main]
fn enable() {}

#[listener]
fn start(_event: StartEvent) -> i32 {
    0
}
