use tsync::tsync;

#[tsync]
pub struct Data {
    #[tsync(type = "string")]
    pub item: u64,
}

#[tsync]
pub enum Event {
    #[tsync]
    Ready,
}
