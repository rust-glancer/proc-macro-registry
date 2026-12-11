use http_request_derive::__exports::http::{HeaderMap, Method};
use http_request_derive::HttpRequest;

#[derive(HttpRequest)]
#[http_request(method = "GET", response = String, path = "/info")]
pub struct Info;

#[derive(HttpRequest)]
#[http_request(path = "/books/{id}", response = String, method = "post")]
pub struct Book {
    pub id: u64,
    #[http_request(header)]
    pub headers: HeaderMap,
}

pub fn endpoint(book: &Book, headers: &mut HeaderMap) -> (Method, String) {
    book.apply_headers(headers);
    (Book::METHOD, book.path())
}
