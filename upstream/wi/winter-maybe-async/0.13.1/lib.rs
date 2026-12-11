use winter_maybe_async::{maybe_async, maybe_async_trait, maybe_await};

#[maybe_async]
pub fn identity<T>(input: T) -> T {
    input
}

#[maybe_async_trait]
pub trait Reader {
    #[maybe_async]
    fn read(&self) -> String;
    fn len(&self) -> usize;
}

pub struct Device(pub String);

#[maybe_async_trait]
impl Reader for Device {
    #[maybe_async]
    fn read(&self) -> String {
        self.0.clone()
    }
    fn len(&self) -> usize {
        self.0.len()
    }
}

pub async fn read_from(device: &Device) -> String {
    maybe_await!(device.read())
}
