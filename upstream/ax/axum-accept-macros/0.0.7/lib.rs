use axum::extract::FromRequestParts;

#[derive(axum_accept::AcceptExtractor)]
pub enum Representation {
    #[accept(mediatype = "text/plain")]
    Text,
    #[accept(mediatype = "application/json")]
    Json,
}

pub fn needs_extractor<T: FromRequestParts<(), Rejection = axum_accept::AcceptRejection>>() {}

pub fn extractor() {
    needs_extractor::<Representation>();
}
