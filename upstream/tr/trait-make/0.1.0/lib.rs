#[trait_make::make(Worker: Send)]
pub trait LocalWorker {
    async fn number() -> u32 {
        7
    }
}

pub struct Service;

impl Worker for Service {}

#[trait_make::make(IntFactory: Send)]
pub trait LocalIntFactory {
    async fn make(&self) -> i32;
    fn stream(&self) -> impl Iterator<Item = i32>;
    fn estimate(&self) -> u32;
}

impl IntFactory for Service {
    async fn make(&self) -> i32 {
        2
    }

    fn stream(&self) -> impl Iterator<Item = i32> + Send {
        [2, 4].into_iter()
    }

    fn estimate(&self) -> u32 {
        2
    }
}

pub async fn exercise() -> (u32, u32, i32) {
    let service = Service;
    (
        <Service as LocalWorker>::number().await,
        <Service as LocalIntFactory>::estimate(&service),
        <Service as LocalIntFactory>::make(&service).await,
    )
}
