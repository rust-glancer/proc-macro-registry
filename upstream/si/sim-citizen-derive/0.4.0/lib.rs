use sim_citizen_derive::{Citizen, non_citizen};

#[derive(Clone, Debug, Default, PartialEq, Citizen)]
#[citizen(symbol = "sample/Point", version = 2)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

#[non_citizen(reason = "host owned", kind = "handle", descriptor = "sample/handle")]
pub struct Handle;

pub fn metadata() -> sim_citizen::CitizenInfo {
    <Point as sim_citizen::CitizenRuntime>::citizen_info()
}
