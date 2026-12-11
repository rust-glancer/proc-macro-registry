use serde::{Deserialize, Serialize};
use someip::*;

#[someip_derive::interface(name("example.status"), version(1, 0))]
pub trait Status {
    fn read(&self, key: u32) -> Result<u32, u32>;
}

#[someip_derive::service_impl(Status)]
pub struct StatusService {}

impl ServiceInstance for StatusService {}

impl Status for StatusService {
    fn read(&self, key: u32) -> Result<u32, u32> {
        Ok(key)
    }
}
