use near_sdk::{near, AccountId, BorshStorageKey, FunctionError, PanicOnDefault, Promise};

#[near(contract_state(key = b"STATE"))]
#[derive(PanicOnDefault)]
pub struct Counter {
    value: u64,
}

#[near(serializers = [borsh])]
#[derive(BorshStorageKey)]
pub enum Key {
    Count,
}

#[derive(FunctionError)]
pub struct Failure;

impl std::fmt::Display for Failure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("failed")
    }
}

#[near(event_json(standard = "counter"))]
pub enum Event {
    #[event_version("1.0.0")]
    Increment { value: u64 },
}

#[near_sdk::ext_contract(remote)]
pub trait Remote {
    fn increment(&self, by: u64);
    fn set_value(&mut self, value: u64);
}

pub fn remote_call(target: AccountId, increment: u64) -> Promise {
    remote::ext(target).increment(increment)
}

pub fn remote_set(target: AccountId, value: u64) -> Promise {
    remote::ext(target).set_value(value)
}
