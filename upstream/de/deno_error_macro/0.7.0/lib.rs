#![allow(dead_code)]

use deno_error::{JsError, JsErrorClass};

#[derive(Debug, thiserror::Error, JsError)]
#[error("invalid input")]
#[class(type)]
#[property("code" = 7u32)]
struct BadInput;

#[derive(Debug, thiserror::Error, JsError)]
#[error("wrapped input")]
struct Wrapped(Box<BadInput>);

#[derive(Debug, thiserror::Error, JsError)]
#[class(generic)]
enum Errors {
    #[error("operation timed out")]
    Timeout,
    #[error("invalid argument")]
    #[class(type)]
    Invalid,
}

fn check() {
    let _: std::borrow::Cow<'static, str> = BadInput.get_class();
    let _: deno_error::AdditionalProperties =
        Wrapped(Box::new(BadInput)).get_additional_properties();
    let _: &(dyn std::error::Error + Send + Sync + 'static) = Errors::Invalid.get_ref();
}
