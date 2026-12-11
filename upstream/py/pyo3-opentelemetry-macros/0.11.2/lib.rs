use pyo3::{PyResult, Python};

#[pyo3_opentelemetry::pypropagate(
    context_guard_name = "attached",
    on_context_extraction_failure = "py_error"
)]
pub fn propagate(py: Python<'_>) -> PyResult<()> {
    Ok(())
}
