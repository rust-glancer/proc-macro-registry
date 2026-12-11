use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};

fn fallback_count() -> u32 {
    5
}

#[pyfunction(signature = (count = fallback_count()), name = "read_count", crate = "pyo3")]
pub fn requested_count(count: u32) -> u32 {
    count
}

#[pyclass(subclass)]
pub struct Base;

#[pyclass(name = "leaf", extends = Base, subclass)]
pub struct Child;

#[allow(deprecated)]
#[pymodule(name = "bindings", gil_used = false)]
fn bindings(_module: &Bound<'_, PyModule>) -> PyResult<()> {
    Ok(())
}

fn convert(value: &Bound<'_, PyAny>) -> PyResult<u32> {
    value.extract()
}

#[derive(FromPyObject)]
pub struct Request {
    #[pyo3(from_py_with = convert)]
    pub count: u32,
}

#[derive(FromPyObject)]
#[pyo3(crate = "pyo3")]
pub struct AliasedRequest(pub u32);

#[derive(IntoPyObject, IntoPyObjectRef)]
pub struct Record {
    pub count: u32,
}

pub fn extract_request(value: Borrowed<'_, '_, PyAny>) -> PyResult<Request> {
    Request::extract(value)
}

pub fn dictionaries<'py>(
    py: Python<'py>,
    owned: Record,
    borrowed: &Record,
) -> PyResult<(Bound<'py, PyDict>, Bound<'py, PyDict>)> {
    Ok((owned.into_pyobject(py)?, borrowed.into_pyobject(py)?))
}

#[pyfunction(signature = (*args, **kwargs))]
fn collect(args: &Bound<'_, PyTuple>, kwargs: Option<&Bound<'_, PyDict>>) -> usize {
    args.len() + kwargs.map_or(0, |values| values.len())
}

#[pyclass(frozen)]
pub struct Snapshot;

pub fn snapshot(py: Python<'_>) -> PyResult<Bound<'_, Snapshot>> {
    Snapshot.into_pyobject(py)
}

#[derive(FromPyObject, IntoPyObject, IntoPyObjectRef)]
pub enum Argument {
    Text(String),
    Count { n: u32 },
}

#[derive(IntoPyObject, IntoPyObjectRef)]
pub struct Point(u32, u32);

#[derive(IntoPyObject, IntoPyObjectRef)]
#[pyo3(transparent)]
pub struct Label {
    text: String,
}

pub fn tuple(py: Python<'_>, value: Point) -> PyResult<Bound<'_, PyTuple>> {
    value.into_pyobject(py)
}
