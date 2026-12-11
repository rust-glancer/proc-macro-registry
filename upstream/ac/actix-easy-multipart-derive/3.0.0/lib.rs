use actix_easy_multipart::{MultipartForm, text::Text};

#[derive(MultipartForm)]
#[multipart(deny_unknown_fields)]
pub struct Upload {
    #[multipart(rename = "caption", limit = "1 KiB")]
    pub title: Text<String>,
}
