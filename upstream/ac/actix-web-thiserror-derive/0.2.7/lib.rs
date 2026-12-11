use actix_web::http::StatusCode;
use actix_web_thiserror::ResponseError;
use thiserror::Error;

#[derive(Debug, Error, ResponseError)]
pub enum CatalogError {
    #[error("no entry")]
    #[response(status = StatusCode::NOT_FOUND)]
    Missing,
    #[error("bad entry")]
    #[response(status = 400)]
    Invalid,
}
