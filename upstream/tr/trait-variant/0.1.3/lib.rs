use trait_variant::make as variant;

#[variant(SendFetcher: Send)]
pub trait LocalFetcher {
    async fn fetch(&self, id: u32) -> String;
    fn retries(&self) -> u32;
}

pub struct Worker;

impl SendFetcher for Worker {
    async fn fetch(&self, id: u32) -> String {
        id.to_string()
    }

    fn retries(&self) -> u32 {
        1
    }
}

#[trait_variant::make(::core::marker::Send)]
pub trait Refresh: std::fmt::Debug {
    async fn refresh(&self);
}

pub async fn fetch_local(worker: &impl LocalFetcher) -> String {
    worker.fetch(42).await
}

#[variant(Remote: Send + Sync)]
pub trait Local: Clone {
    async fn load(&self) -> u32;
}

pub fn send_and_sync<T: Remote>(service: &T) -> impl Future<Output = u32> + Send + Sync {
    Remote::load(service)
}
