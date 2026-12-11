#[bitte::bitte]
pub trait Service {
    async fn status(&self, key: u32) -> String;
}

pub struct Api;

#[bitte::bitte]
impl Service for Api {
    async fn status(&self, key: u32) -> String {
        key.to_string()
    }
}
