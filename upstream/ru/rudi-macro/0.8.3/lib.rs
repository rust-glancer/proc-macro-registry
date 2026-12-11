use rudi::{DefaultProvider, Provider, SingleOwner, Singleton, Transient};

#[Singleton]
pub struct Service;

#[Transient]
pub fn greeting() -> String {
    String::new()
}

#[SingleOwner]
pub async fn response() -> u32 {
    4
}

pub fn providers() -> (Provider<Service>, Provider<String>, Provider<u32>) {
    (
        Service::provider(),
        greeting::provider(),
        response::provider(),
    )
}
