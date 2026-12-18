use actix_web::ResponseError;
use serwus::server::json_error::{ErrorBuilder, JsonErrorType};
use serwus_derive::{Canceled, EmptyStats, ResponseFromBuilder};
use std::fmt;

#[derive(EmptyStats)]
pub struct Statistics;

#[derive(Canceled, Debug, ResponseFromBuilder)]
pub enum Failure {
    Canceled,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("task canceled")
    }
}

impl From<&Failure> for ErrorBuilder {
    fn from(error: &Failure) -> Self {
        ErrorBuilder::new(
            actix_web::http::StatusCode::BAD_REQUEST,
            JsonErrorType::BadRequest,
            error,
        )
    }
}

pub fn response(error: &Failure) -> actix_web::HttpResponse {
    error.error_response()
}
