#[feignhttp::feign("https://example.invalid")]
pub trait Api {
    #[get("/status")]
    async fn status(&self) -> feignhttp::Result<String>;
}

#[derive(feignhttp::Context)]
pub struct RequestContext {
    #[param]
    pub region: String,
}

#[derive(feignhttp::Feign)]
pub struct LegacyContext {
    #[header]
    pub category: String,
}

#[feignhttp::get("https://example.invalid/status")]
pub async fn status() -> feignhttp::Result<String> {}

#[feignhttp::post("https://example.invalid/status")]
pub async fn create() -> feignhttp::Result<String> {}

#[feignhttp::put("https://example.invalid/status")]
pub async fn replace() -> feignhttp::Result<String> {}

#[feignhttp::delete("https://example.invalid/status")]
pub async fn remove() -> feignhttp::Result<String> {}

#[feignhttp::patch("https://example.invalid/status")]
pub async fn update() -> feignhttp::Result<String> {}
