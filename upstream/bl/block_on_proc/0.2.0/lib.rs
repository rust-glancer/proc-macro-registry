use block_on_proc::block_on;

pub struct Client(pub u32);

#[block_on("tokio")]
impl Client {
    pub fn identity(&self) -> u32 {
        self.0
    }

    pub async fn add(&self, amount: u32) -> u32 {
        self.0 + amount
    }

    pub fn changed(&self) -> bool {
        self.0 != 0
    }
}

#[block_on("async-std")]
impl Client {
    pub async fn blank() -> Self {
        Self(0)
    }
}

pub fn load() -> u32 {
    Client::blank_blocking().add_blocking(3)
}
