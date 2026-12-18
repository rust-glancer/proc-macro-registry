use pyo3::prelude::*;
use solders_macros::{enum_original_mapping, rpc_id_getter, EnumIntoPy};

#[derive(Debug)]
pub enum OriginalState {
    Ready,
    Waiting,
}

#[enum_original_mapping(OriginalState)]
pub enum State {
    Ready,
    Waiting,
}

#[derive(EnumIntoPy)]
pub enum Item {
    Count(u64),
    Name(String),
}

struct RequestBase {
    id: u64,
}

#[pyclass]
pub struct Request {
    base: RequestBase,
}

#[rpc_id_getter]
#[pymethods]
impl Request {}
