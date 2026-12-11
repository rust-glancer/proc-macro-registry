use pyo3::types::PyAny;
use pyo3::{Bound, FromPyObject, IntoPy, PyObject, PyResult, Python};

#[derive(dict_derive::FromPyObject, dict_derive::IntoPyObject)]
pub struct Settings {
    pub count: u32,
    pub label: Option<String>,
}

pub fn extract(dict: &Bound<'_, PyAny>) -> PyResult<Settings> {
    Settings::extract_bound(dict)
}

pub fn convert(settings: Settings, py: Python<'_>) -> PyObject {
    settings.into_py(py)
}
