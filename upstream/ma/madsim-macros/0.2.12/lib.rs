#![allow(unexpected_cfgs)]

use ::madsim::{service, Request};
use serde::{Deserialize, Serialize};

#[derive(Request, Serialize, Deserialize)]
#[rtype(String)]
pub struct Ping(pub String);

#[derive(Clone)]
pub struct Echo;

#[service]
impl Echo {
    #[rpc]
    async fn ping(&self, request: Ping) -> String {
        request.0
    }
}

#[cfg(madsim)]
#[madsim_macros::main]
pub async fn probe() -> bool {
    true
}

#[cfg(madsim)]
#[madsim_macros::test]
async fn simulated_test() {
    assert!(probe());
}

#[cfg(madsim)]
extern crate self as tokio;

#[cfg(madsim)]
pub mod madsim {
    pub use ::madsim::runtime;
}

#[cfg(madsim)]
#[madsim_macros::tokio_main]
pub async fn facade_probe() -> bool {
    true
}

#[cfg(madsim)]
#[madsim_macros::tokio_test]
async fn facade_test() {
    assert!(facade_probe());
}
