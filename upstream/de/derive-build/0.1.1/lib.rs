use derive_build::Build;

#[derive(Build)]
pub struct Request {
    #[required]
    url: String,
    #[required]
    port: u16,
    #[default = 10]
    timeout: u32,
    path: Option<String>,
    messages: Vec<String>,
}

pub fn request() -> Request {
    Request::new("example.com", 443)
        .path("test")
        .message("hello")
}
