use pyo3::prelude::*;
use pyo3_helper_macros::{py3_bind, py3_bind_pub};

#[pyclass]
pub struct Counter(u32);

#[py3_bind]
impl Counter {
    pub fn value(&self) -> Result<u32, String> {
        Ok(self.0)
    }
}

#[pyclass]
pub struct Other(u32);

#[py3_bind_pub]
impl Other {
    pub fn value(&self) -> Result<u32, String> {
        Ok(self.0)
    }
}
