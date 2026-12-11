use enum2contract::EnumContract;

#[derive(EnumContract)]
pub enum Requests {
    #[topic("node/{id}/start")]
    Start { counter: u64 },

    #[topic("node/stop")]
    Stop,
}
