use dioxus_fullstack::{HeaderMap, ServerFnError, delete, get as fetch, patch, post, put, server};

#[fetch("/api/status", headers: HeaderMap)]
pub async fn status() -> Result<u32, ServerFnError> {
    let _ = headers;
    Ok(1)
}

#[post("/api/post")]
pub async fn create(value: u32) -> Result<u32, ServerFnError> {
    Ok(value)
}

#[put("/api/put")]
pub async fn replace(value: u32) -> Result<u32, ServerFnError> {
    Ok(value)
}

#[delete("/api/delete")]
pub async fn remove() -> Result<u32, ServerFnError> {
    Ok(1)
}

#[patch("/api/patch")]
pub async fn change(value: u32) -> Result<u32, ServerFnError> {
    Ok(value)
}

#[server(prefix = "/api", endpoint = "/legacy")]
pub async fn legacy() -> Result<u32, ServerFnError> {
    Ok(1)
}

pub async fn call_from_client() -> Result<u32, ServerFnError> {
    status().await
}
