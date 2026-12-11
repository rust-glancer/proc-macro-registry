use vine_axum_macros::{controller, get};

pub struct Status;

#[controller]
impl Status {
    #[get("/status")]
    pub async fn status(&self) -> &'static str {
        "ready"
    }
}
