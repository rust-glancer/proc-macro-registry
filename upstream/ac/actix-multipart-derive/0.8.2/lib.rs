use actix_multipart::form::{MultipartCollect, MultipartForm, bytes::Bytes};
use actix_web::HttpResponse;

#[derive(MultipartForm)]
#[multipart(deny_unknown_fields, duplicate_field = "deny", max_parts = 4)]
pub struct Upload {
    #[multipart(rename = "file", limit = "20 KiB")]
    pub contents: Bytes,
}

#[derive(actix_multipart_derive::MultipartForm)]
pub struct PlainUpload {
    pub contents: Bytes,
}

pub async fn upload(form: MultipartForm<Upload>) -> HttpResponse {
    let count = form.0.contents.data.len();
    let _ = PlainUpload::limit("contents");
    HttpResponse::Ok().body(count.to_string())
}
