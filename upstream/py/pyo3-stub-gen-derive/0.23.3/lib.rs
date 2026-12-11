use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pyclass_enum, gen_stub_pyfunction};

#[gen_stub_pyclass]
#[pyo3::pyclass(module = "demo", name = "Row")]
pub struct Record {
    #[pyo3(get)]
    pub value: u32,
}

#[gen_stub_pyclass_enum]
#[pyo3::pyclass]
pub enum Status {
    Ready,
    Closed,
}

#[gen_stub_pyfunction(module = "demo")]
#[pyo3::pyfunction]
pub fn increment(value: u32) -> u32 {
    value + 1
}
