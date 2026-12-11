use serde::{Deserialize, Serialize};
use serde_evolve::Versioned;

#[derive(Versioned)]
#[versioned(chain(Old, Current), mode = "infallible", transparent = true)]
pub struct Data(u32);

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Old {
    value: u16,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Current {
    value: u32,
}

impl From<Old> for Current {
    fn from(value: Old) -> Self {
        Self {
            value: value.value.into(),
        }
    }
}

impl From<Current> for Data {
    fn from(value: Current) -> Self {
        Self(value.value)
    }
}

impl From<&Data> for Current {
    fn from(value: &Data) -> Self {
        Self { value: value.0 }
    }
}

pub fn active_version(data: &Data) -> u32 {
    DataVersions::from(data).version()
}
