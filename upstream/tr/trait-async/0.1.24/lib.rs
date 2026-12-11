use trait_async::trait_async;

#[trait_async]
pub trait Reader {
    async fn read(&self, key: String) -> u32;
}

#[trait_async(?Send)]
pub trait LocalReader {
    async fn read(&self, key: String) -> u32;
}

pub struct Local;

#[trait_async(?Send)]
impl LocalReader for Local {
    async fn read(&self, key: String) -> u32 {
        key.len() as u32
    }
}

#[trait_async]
pub trait Notify {
    async fn notify(&self) {}
}

#[trait_async(?Send)]
pub trait MutReader {
    async fn read(&mut self, key: String) -> u32;
}

#[trait_async(?Send)]
impl MutReader for Local {
    async fn read(&mut self, key: String) -> u32 {
        key.len() as u32
    }
}
