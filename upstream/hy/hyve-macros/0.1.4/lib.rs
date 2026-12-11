use hyve::prelude::*;

#[hyve::model]
pub struct Project {
    #[validate(len = 1..=80)]
    pub title: String,
}

#[hyve::server(GET "/ready")]
pub async fn ready() -> HyveResult<bool> {
    Ok(true)
}

#[hyve::test]
async fn scope_is_available() {
    std::future::ready(()).await;
}
