pub trait SanitizeAppError {
    fn sanitize_app_error_fields(&mut self);
}

pub enum Response {
    Error(String),
}

pub struct Envelope {
    pub response: Option<Response>,
}

pub fn sanitize_app_error(value: &str) -> String {
    value.to_owned()
}

megacommerce_shared_sanitize_derive::sanitize_app_error!(Envelope, Response);
