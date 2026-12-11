pub mod commands {
    pub struct Change(pub u32);
    pub struct Cache;

    #[cqrsy::command]
    pub async fn execute(request: Change, _cache: &mut Cache) -> u32 {
        request.0
    }
}

pub mod queries {
    use std::sync::Arc;

    pub struct Get;
    pub struct Left;
    pub struct Right;

    #[cqrsy::query]
    pub async fn execute(_: Get, _left: &Left, _right: Arc<Right>) -> u32 {
        0
    }
}
