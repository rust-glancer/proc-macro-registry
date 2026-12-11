#![allow(dead_code)]

use axum_typed_multipart::{TryFromField, TryFromMultipart};

struct AppState;

#[derive(TryFromField)]
#[try_from_field(rename_all = "snake_case")]
enum Color {
    LightBlue,
    #[field(rename = "gray")]
    Gray,
}

#[derive(TryFromMultipart)]
#[try_from_multipart(strict, state = AppState)]
struct Upload {
    color: Color,
    #[form_data(default, limit = "1MB", field_name = "description")]
    text: String,
}
