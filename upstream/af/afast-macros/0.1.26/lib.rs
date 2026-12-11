use afast::{FromFormData, Tag, get, handler, register, register_ordinary, register_with_path};

#[handler(desc("Local health"))]
async fn health() -> afast::Result<String> {
    Ok("ok".to_owned())
}

#[get(desc("Local result"))]
async fn sample() -> afast::HttpResult<String> {
    Ok("sample".to_owned())
}

#[derive(FromFormData, Tag)]
pub struct Input {
    pub name: String,
}

pub fn check() -> [afast::HandlerEntry; 3] {
    [
        register!(health),
        register_ordinary!(sample),
        register_with_path!(health, "api"),
    ]
}

#[afast::post(desc("Local post"))]
async fn sample_post() -> afast::HttpResult<String> {
    Ok("post".to_owned())
}

#[afast::put(desc("Local put"))]
async fn sample_put() -> afast::HttpResult<String> {
    Ok("put".to_owned())
}

#[afast::patch(desc("Local patch"))]
async fn sample_patch() -> afast::HttpResult<String> {
    Ok("patch".to_owned())
}

#[afast::delete(desc("Local delete"))]
async fn sample_delete() -> afast::HttpResult<String> {
    Ok("delete".to_owned())
}

#[afast::ws(desc("Local WebSocket"))]
async fn chat(_sender: afast::WsSender, _receiver: afast::WsReceiver) -> afast::Result<()> {
    Ok(())
}

#[afast::sse(desc("Local events"))]
async fn events(_sender: afast::SseSender) -> afast::Result<()> {
    Ok(())
}

pub fn additional_entries() -> [afast::HandlerEntry; 4] {
    let _ = afast::register_ws!(chat);
    let _ = afast::register_sse!(events);
    [
        register_ordinary!(sample_post),
        register_ordinary!(sample_put),
        register_ordinary!(sample_patch),
        register_ordinary!(sample_delete),
    ]
}
