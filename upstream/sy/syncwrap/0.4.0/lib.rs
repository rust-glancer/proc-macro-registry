#[syncwrap::wrap]
pub async fn wrapped() -> u32 {
    1
}

#[syncwrap::clone]
pub async fn read(key: u32) -> u32 {
    key
}

pub struct Keys;
pub struct KeysBlocking;

#[syncwrap::clone_impl]
impl Keys {
    pub async fn first(&self) -> u32 {
        1
    }
}
