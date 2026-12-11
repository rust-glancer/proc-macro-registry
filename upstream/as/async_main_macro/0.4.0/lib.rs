use async_main::LocalSpawner;

#[async_main::async_main]
async fn main(spawner: LocalSpawner) {
    consume(spawner).await;
}

async fn consume(_: LocalSpawner) {}
