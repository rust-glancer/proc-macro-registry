async fn tick() {}

#[mini_tokio::main]
pub async fn start() {
    tick().await;
}

pub const START: fn() = start;
