use syncify::syncify;

#[syncify(blocking)]
pub mod asynchronous {
    async fn inner(value: u32) -> u32 {
        value
    }

    pub async fn get(value: u32) -> u32 {
        inner(value).await
    }
}

pub fn use_blocking() -> u32 {
    blocking::get(1)
}
