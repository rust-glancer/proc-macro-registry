pub mod async_std_main {
    #[pyo3_asyncio::async_std::main]
    pub async fn main() -> pyo3::PyResult<()> {
        Ok(())
    }
}

pub mod tokio_main {
    #[pyo3_asyncio::tokio::main(flavor = "current_thread")]
    pub async fn main() -> pyo3::PyResult<()> {
        Ok(())
    }
}

#[pyo3_asyncio::async_std::test]
pub async fn async_std_case() -> pyo3::PyResult<()> {
    Ok(())
}

#[pyo3_asyncio::tokio::test]
pub fn tokio_case(_event_loop: pyo3::PyObject) -> pyo3::PyResult<()> {
    Ok(())
}
