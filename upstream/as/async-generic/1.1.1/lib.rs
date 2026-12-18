use async_generic::async_generic;

pub struct Config;

#[async_generic(async_signature(config: &Config, id: u32))]
pub fn load(id: u32) -> u32 {
    if _async {
        let _ = config;
    }
    id
}

pub async fn check() -> u32 {
    load(1) + load_async(&Config, 1).await
}

#[async_generic]
pub fn read(value: u32) -> u32 {
    if _async {
        load_async(&Config, value).await
    } else {
        load(value)
    }
}

pub async fn read_check() -> u32 {
    read(1) + read_async(1).await
}
