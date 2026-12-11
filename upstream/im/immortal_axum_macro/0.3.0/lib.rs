use immortal_axum_macro::IntoResponse;

#[derive(serde::Serialize, IntoResponse)]
pub struct Message<T: serde::Serialize> {
    pub value: T,
}

pub fn response(value: String) -> axum::response::Response {
    axum::response::IntoResponse::into_response(Message { value })
}
